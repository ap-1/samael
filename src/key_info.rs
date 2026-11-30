use quick_xml::events::BytesText;
use quick_xml::Writer;
use serde::Deserialize;
use std::io::{self, Write};

use crate::schema::EncryptedKey;
use crate::traits::ToXml;

const NAME: &str = "ds:KeyInfo";
const SCHEMA: &str = "xmlns:ds";

#[derive(Clone, Debug, Deserialize, Hash, Eq, PartialEq, Ord, PartialOrd)]
pub struct KeyInfo {
    #[serde(rename = "@Id")]
    pub id: Option<String>,
    #[serde(rename = "X509Data")]
    pub x509_data: Option<X509Data>,
}

impl ToXml for KeyInfo {
    fn write_xml<W: Write>(&self, writer: &mut Writer<W>) -> io::Result<()> {
        writer
            .create_element(NAME)
            .with_attributes(self.id.as_deref().map(|id| ("Id", id)))
            .write_inner_content(|writer| {
                if let Some(x509_data) = &self.x509_data {
                    x509_data.write_xml(writer)?;
                }
                Ok(())
            })?;
        Ok(())
    }
}

const X509_DATA_NAME: &str = "ds:X509Data";

#[derive(Clone, Debug, Deserialize, Hash, Eq, PartialEq, Ord, PartialOrd)]
pub struct X509Data {
    #[serde(rename = "X509Certificate")]
    pub certificates: Vec<String>,
}

impl ToXml for X509Data {
    fn write_xml<W: Write>(&self, writer: &mut Writer<W>) -> io::Result<()> {
        writer
            .create_element(X509_DATA_NAME)
            .write_inner_content(|writer| {
                for certificate in &self.certificates {
                    writer
                        .create_element("ds:X509Certificate")
                        .write_text_content(BytesText::new(certificate.as_str()))?;
                }
                Ok(())
            })?;
        Ok(())
    }
}

#[derive(Clone, Debug, Deserialize, Hash, Eq, PartialEq, Ord, PartialOrd)]
pub struct EncryptedKeyInfo {
    #[serde(rename = "@Id")]
    pub id: Option<String>,
    #[serde(alias = "@xmlns:dsig", alias = "@xmlns:ds")]
    pub ds: String,
    #[serde(rename = "EncryptedKey")]
    pub encrypted_key: Option<EncryptedKey>,
    #[serde(rename = "RetrievalMethod")]
    pub retrieval_method: Option<RetrievalMethod>,
}

const RETRIEVAL_METHOD_NAME: &str = "ds:RetrievalMethod";

#[derive(Clone, Debug, Deserialize, Hash, Eq, PartialEq, Ord, PartialOrd)]
pub struct RetrievalMethod {
    #[serde(rename = "@URI")]
    pub uri: String,
}

impl ToXml for RetrievalMethod {
    fn write_xml<W: Write>(&self, writer: &mut Writer<W>) -> io::Result<()> {
        writer
            .create_element(RETRIEVAL_METHOD_NAME)
            .with_attribute(("URI", self.uri.as_str()))
            .write_empty()?;
        Ok(())
    }
}

impl ToXml for EncryptedKeyInfo {
    fn write_xml<W: Write>(&self, writer: &mut Writer<W>) -> io::Result<()> {
        writer
            .create_element(NAME)
            .with_attributes(self.id.as_deref().map(|id| ("Id", id)))
            .with_attribute((SCHEMA, self.ds.as_str()))
            .write_inner_content(|writer| {
                if let Some(encrypted_key) = &self.encrypted_key {
                    encrypted_key.write_xml(writer)?;
                }
                if let Some(retrieval_method) = &self.retrieval_method {
                    retrieval_method.write_xml(writer)?;
                }
                Ok(())
            })?;
        Ok(())
    }
}
