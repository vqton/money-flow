#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntrySide {
    Debit,
    Credit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AccountCode(u16);

impl TryFrom<u32> for AccountCode {
    type Error = &'static str;

    fn try_from(value: u32) -> Result<Self, Self::Error> {
        let code = u16::try_from(value).map_err(|_| "account code out of u16 range")?;
        if code == 0 {
            return Err("account code must be non-zero");
        }
        Ok(Self(code))
    }
}
