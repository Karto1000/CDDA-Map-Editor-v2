use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ToastType {
    Success,
    Info,
    Error,
}

#[derive(Debug, Clone, Serialize)]
pub struct ToastMessage {
    #[serde(rename = "type")]
    pub ty: ToastType,
    pub message: String,
}

impl Into<ToastMessage> for anyhow::Error {
    fn into(self) -> ToastMessage {
        ToastMessage::error(self.to_string())
    }
}

impl ToastMessage {
    pub fn success(message: impl Into<String>) -> Self {
        Self {
            ty: ToastType::Success,
            message: message.into(),
        }
    }

    pub fn error(message: impl Into<String>) -> Self {
        Self {
            ty: ToastType::Error,
            message: message.into(),
        }
    }

    pub fn info(message: impl Into<String>) -> Self {
        Self {
            ty: ToastType::Info,
            message: message.into(),
        }
    }
}
