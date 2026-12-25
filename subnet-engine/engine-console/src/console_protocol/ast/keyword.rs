use super::Expression;
use crate::_protocol::Span;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Keyword {
    pub keyword: Box<[u8]>,
    pub span: Span,
    pub expr: Expression,
}
