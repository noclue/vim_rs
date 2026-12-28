//! Shared generated support for binding models.

/// Transparent base64 leaf for map values whose schema is `format: byte`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct Base64Bytes(pub Vec<u8>);

impl midiserde::Serialize for Base64Bytes {
    fn begin(&self) -> midiserde::protocol::ser::Fragment<'_> {
        midiserde::with::base64::serialize(&self.0)
    }
}

midiserde::protocol::make_place!(Place);

impl midiserde::protocol::de::Visitor for Place<Base64Bytes> {
    fn string(&mut self, s: &str) -> midiserde::protocol::Result<()> {
        let mut decoded = None;
        {
            let visitor = midiserde::with::base64::begin(&mut decoded);
            visitor.string(s)?;
        }
        self.out = Some(Base64Bytes(
            decoded.ok_or(midiserde::protocol::Error)?,
        ));
        Ok(())
    }
}

impl midiserde::Deserialize for Base64Bytes {
    fn begin(out: &mut Option<Self>) -> &mut dyn midiserde::protocol::de::Visitor {
        Place::new(out)
    }
}
