#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tag {
    Alpha,
    Beta,
    Gamma,
}

macro_rules! tag_label {
    ($tag:expr, $($variant:ident => $label:literal),+ $(,)?) => {
        match $tag {
            $(Tag::$variant => $label,)+
        }
    };
}

pub fn label_for(tag: Tag) -> &'static str {
    tag_label!(tag, Alpha => "alpha", Beta => "beta", Gamma => "gamma")
}
