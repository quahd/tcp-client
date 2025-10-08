use thiserror::Error;
#[derive(Debug, Error)]
pub enum ErrorMess {
    #[error("establish connect fail, {0}")]
    WsaError(i32),

    #[error("convert fail string from bytes to u32")]
    ConvertError
}
