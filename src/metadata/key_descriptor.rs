use crate::key_info::KeyInfo;
use crate::metadata::EncryptionMethod;
use crate::traits::ToXml;
use quick_xml::Writer;
use serde::Deserialize;
use std::io::{self, Write};

const NAME: &str = "md:KeyDescriptor";

#[derive(Clone, Debug, Deserialize, Hash, Eq, PartialEq, Ord, PartialOrd)]
pub struct KeyDescriptor {
    #[serde(rename = "@use")]
    pub key_use: Option<String>,
    #[serde(rename = "KeyInfo")]
    pub key_info: KeyInfo,
    #[serde(rename = "EncryptionMethod")]
    pub encryption_methods: Option<Vec<EncryptionMethod>>,
}

impl KeyDescriptor {
    pub fn is_signing(&self) -> bool {
        self.key_use
            .as_ref()
            .map(|u| u == "signing")
            .unwrap_or(false)
    }
}

impl ToXml for KeyDescriptor {
    fn write_xml<W: Write>(&self, writer: &mut Writer<W>) -> io::Result<()> {
        writer
            .create_element(NAME)
            .with_attributes(self.key_use.as_deref().map(|v| ("use", v)))
            .write_inner_content(|writer| {
                self.key_info.write_xml(writer)?;

                if let Some(encryption_methods) = &self.encryption_methods {
                    for method in encryption_methods {
                        method.write_xml(writer)?;
                    }
                }
                Ok(())
            })?;
        Ok(())
    }
}
