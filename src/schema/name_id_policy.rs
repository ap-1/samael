use crate::traits::ToXml;
use quick_xml::Writer;
use serde::Deserialize;
use std::io::{self, Write};

const NAME: &str = "saml2p:NameIDPolicy";

#[derive(Clone, Debug, Deserialize, Default, Hash, Eq, PartialEq, Ord, PartialOrd)]
pub struct NameIdPolicy {
    #[serde(rename = "@Format")]
    pub format: Option<String>,
    #[serde(rename = "@SPNameQualifier")]
    pub sp_name_qualifier: Option<String>,
    #[serde(rename = "@AllowCreate")]
    pub allow_create: Option<bool>,
}

impl ToXml for NameIdPolicy {
    fn write_xml<W: Write>(&self, writer: &mut Writer<W>) -> io::Result<()> {
        let allow_create = self.allow_create.map(|v| v.to_string());

        writer
            .create_element(NAME)
            .with_attributes(self.format.as_deref().map(|v| ("Format", v)))
            .with_attributes(
                self.sp_name_qualifier
                    .as_deref()
                    .map(|v| ("SPNameQualifier", v)),
            )
            .with_attributes(allow_create.as_deref().map(|v| ("AllowCreate", v)))
            .write_empty()?;
        Ok(())
    }
}
