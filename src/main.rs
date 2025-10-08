use crate::define::ErrorMess;
use windows::Win32::{Networking::WinSock::*};
use std::fs::remove_dir_all;
use std::{net::Ipv4Addr};
use std::io::{self};
use std::collections::HashMap;
use std::time::Duration;
use std::thread;
mod define;
use rand::{Rng};


fn main() -> Result<(), ErrorMess> {
    let sock: SOCKET = init_socket()?;
    let server_addr: SOCKADDR_IN = init_addr_server()?;
    connect_server(sock, server_addr)?;

    loop {
        println!("nhập thông điệp gửi đi: ");
        let mut input = String::new();
        io::stdin().read_line(&mut input).expect("lỗi khi nhận input");
        input = input.trim().to_string();
        send_mess(&input, sock)?;
       // send_mess(sock)?;
    }
    //send_mess(sock)?;
}
pub fn init_socket() -> Result< SOCKET, ErrorMess> {
    let mut wsa_data = WSADATA::default();
    let i_result = unsafe { WSAStartup(0x0202, &mut wsa_data) };
    if i_result != 0 {
        let code = unsafe {WSAGetLastError().0};
        unsafe {WSACleanup()};
        return Err(ErrorMess::WsaError(code))
    }
    let sock: SOCKET = match unsafe { socket(2, WINSOCK_SOCKET_TYPE(1), 6) } 
    {
        Ok(socket) => socket,
        Err(_e) => {
            let code = unsafe { WSAGetLastError().0 };
            unsafe {WSACleanup()};
            return Err(ErrorMess::WsaError(code))
        }
    };
    Ok(sock)
}
pub fn init_addr_server() -> Result<SOCKADDR_IN, ErrorMess> {
    let ip = Ipv4Addr::new(127, 0, 0, 1);
    let ip_u32 = u32::from(ip).to_be();  //địa chỉ và cổng luôn lưu theo chuẩn big-endian.

    let server_addr: SOCKADDR_IN = SOCKADDR_IN {
        sin_family: AF_INET,
        sin_port: unsafe {htons(9999)},
        sin_addr:  IN_ADDR { S_un: IN_ADDR_0 {S_addr: ip_u32} },
        sin_zero: [0; 8],
    };
    Ok(server_addr)
}
pub fn connect_server(sock:SOCKET ,server_addr: SOCKADDR_IN) -> Result<(), ErrorMess>{
    let i_result =  unsafe {connect(sock, 
                                            &server_addr as *const SOCKADDR_IN as *const SOCKADDR,
                                            std::mem::size_of::<SOCKADDR_IN>() as i32)};
    if i_result == SOCKET_ERROR{
        let code = unsafe {WSAGetLastError().0};
        unsafe {WSACleanup()};
        unsafe  {closesocket(sock)};
        return Err(ErrorMess::WsaError(code))
    }
    Ok(())
}
pub fn u32_to_vec(num: u32) -> Vec<u8> {
    let vec_num: Vec<u8> = num.to_be_bytes().to_vec();
    vec_num
}
pub fn handle_pack_num(len_pack: u32) -> u32 {
    let mut number_pack =  ( len_pack / 12 ) as u32;
    let sodu = len_pack % 12;
    if sodu != 0 {
        number_pack += 1;
    }
    number_pack
}
pub fn send_mess(input: &str, sock: SOCKET) -> Result<(), ErrorMess> {
    let mut str = String::from("hello server, Iam Client  ");
    str.push_str(" : ");
    str.push_str(&input);
    let buf: &[u8] = str.as_bytes();
    let total_pack = handle_pack_num(buf.len() as u32);
    for (stt, chunk) in buf.chunks(12).enumerate() {
        
        let chunked = vec![
            u32_to_vec(stt as u32),
            u32_to_vec(total_pack),
            u32_to_vec(chunk.len() as u32),
            chunk.to_vec()
        ].concat();
        let i_result = unsafe {send(sock, 
                                                &chunked, 
                                                SEND_RECV_FLAGS(0))};
        if i_result == SOCKET_ERROR {
            let code = unsafe {WSAGetLastError().0};
            if code == 10054 {
                panic!("dừng chương trình do server đã tắt");
            }
            unsafe { closesocket(sock) }; 
            unsafe { WSACleanup() };
            return Err(ErrorMess::WsaError(code))
        }
    }
    thread::sleep(Duration::from_secs(1));
    receive_mess(sock)?;
    // thread::sleep(Duration::from_secs(3));
    // receive_mess(sock)?;
    // let i_result = unsafe {closesocket(sock)};
    // if i_result == SOCKET_ERROR {
    //     let code = unsafe {WSAGetLastError().0};
    //     unsafe { closesocket(sock) }; 
    //     unsafe { WSACleanup() };
    //     return Err(ErrorMess::WsaError(code))
    // }
    // unsafe { WSACleanup() };
    Ok(())
}
pub fn convert_bytes_to_u32(bytes: &[u8]) -> Result<u32, ErrorMess> {
    if bytes.len() == 4 {
        // map_err sẽ chạy nếu kết quả trước đó khác Ok, bên trong là 1 closure chuyển kiểu Err T->F
        let arr: [u8; 4] = bytes.try_into().map_err(|_| ErrorMess::ConvertError)?;
        Ok(u32::from_be_bytes(arr))
    } else {
        Err(ErrorMess::ConvertError)
    }
}
pub fn receive_mess (sock: SOCKET) ->  Result <(), ErrorMess>{
    let mut mess: HashMap<u32, Vec<u8>> = HashMap::new();
    let mut num_pack = 0;
    loop{
        let mut buf:[u8; 24] = [0u8; 24];
        let i_result = unsafe { recv(sock, 
                                        &mut buf, 
                                        SEND_RECV_FLAGS(0))};
        if i_result > 0 {
            let stt_new: u32 = convert_bytes_to_u32(&buf[0..4])?;

            num_pack = convert_bytes_to_u32(&buf[4..8])?;

            let _len_pack = convert_bytes_to_u32(&buf[8..12])?;

            let content: Vec<u8> = buf[12..].to_vec();
            mess.insert( stt_new , content);

            if stt_new == num_pack-1 {
                let mut mess_fin = vec![];
                for i in 0..num_pack as usize {
                    let stt = (i) as u32;
                    if let Some(mess_small) = mess.get(&stt){
                        mess_fin.push(mess_small.clone());
                    }else{
                        println!("lỗi tại stt {stt}");
                    }
                }
                let result = mess_fin.concat();
                println!("[SERVER ECHO]: ");
                let lpbuffer_read = String::from_utf8_lossy(&result).to_string();
                println!("{}",lpbuffer_read);

                num_pack = 0;
                mess.clear();
                break;
            }
            continue;
        } else if i_result == 0 {
            break;
        }
        else {
            let code = unsafe {WSAGetLastError().0};
            unsafe { WSACleanup() };
            unsafe { closesocket(sock)};
            return Err(ErrorMess::WsaError(code))
        }
    }
    Ok(())
}