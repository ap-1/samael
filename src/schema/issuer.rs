use crate::traits::ToXml;
use quick_xml::events::BytesText;
use quick_xml::Writer;
use serde::Deserialize;
use std::io::{self, Write};

const NAME: &str = "saml2:Issuer";
const SCHEMA: (&str, &str) = ("xmlns:saml2", "urn:oasis:names:tc:SAML:2.0:assertion");

#[derive(Clone, Debug, Deserialize, Default, Hash, Eq, PartialEq, Ord, PartialOrd)]
pub struct Issuer {
    #[serde(rename = "@NameQualifier")]
    pub name_qualifier: Option<String>,
    #[serde(rename = "@SPNameQualifier")]
    pub sp_name_qualifier: Option<String>,
    #[serde(rename = "@Format")]
    pub format: Option<String>,
    #[serde(rename = "@SPProvidedID")]
    pub sp_provided_id: Option<String>,
    #[serde(rename = "$value")]
    pub value: Option<String>,
}

impl ToXml for Issuer {
    fn write_xml<W: Write>(&self, writer: &mut Writer<W>) -> io::Result<()> {
        let element = writer
            .create_element(NAME)
            .with_attribute(SCHEMA)
            .with_attributes(self.name_qualifier.as_deref().map(|v| ("NameQualifier", v)))
            .with_attributes(
                self.sp_name_qualifier
                    .as_deref()
                    .map(|v| ("SPNameQualifier", v)),
            )
            .with_attributes(self.format.as_deref().map(|v| ("Format", v)))
            .with_attributes(self.sp_provided_id.as_deref().map(|v| ("SPProvidedID", v)));

        match &self.value {
            Some(value) => element.write_text_content(BytesText::new(value))?,
            None => element.write_inner_content(|_| Ok(()))?,
        };
        Ok(())
    }
}
