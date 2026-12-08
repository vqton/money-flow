pub struct LineSlice<'a> {
    pub account: &'a str,
    pub raw: &'a str,
}

impl<'a> LineSlice<'a> {
    pub fn parse(raw: &'a str) -> Option<Self> {
        let (account, _) = raw.split_once(':')?;
        Some(Self { account: account.trim(), raw })
    }
}
