use std::fmt;

#[derive(Clone, Debug)]
pub struct ClipboardItem {
    pub id: String,
    pub content: String,
    pub content_type: String,
    pub source_app: String,
    pub source_title: String,
    pub captured_at: String,
    pub hash: String,
    pub language: String,
    pub sensitivity: String,
    pub tags: Vec<String>,
    pub detections: Vec<Detection>,
    pub transforms: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct Detection {
    pub kind: String,
    pub severity: String,
    pub action: String,
    pub count: usize,
}

#[derive(Clone, Debug)]
pub struct BundleItemRef {
    pub item_id: String,
    pub role: String,
    pub note: String,
}

#[derive(Clone, Debug)]
pub struct ContextBundle {
    pub id: String,
    pub name: String,
    pub target: String,
    pub created_at: String,
    pub summary: String,
    pub items: Vec<BundleItemRef>,
}

#[derive(Debug)]
pub struct AppError {
    pub message: String,
    pub code: i32,
}

impl AppError {
    pub fn new(message: impl Into<String>, code: i32) -> Self {
        Self {
            message: message.into(),
            code,
        }
    }
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.message)
    }
}

pub type AppResult<T> = Result<T, AppError>;
