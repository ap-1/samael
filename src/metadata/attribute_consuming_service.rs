use crate::attribute::AttributeValue;
use crate::metadata::LocalizedName;
use crate::traits::ToXml;
use quick_xml::Writer;
use serde::Deserialize;
use std::io::{self, Write};

const NAME: &str = "md:AttributeConsumingService";

#[derive(Clone, Debug, Deserialize, Hash, Eq, PartialEq, Ord, PartialOrd)]
pub struct AttributeConsumingService {
    #[serde(rename = "@index")]
    pub index: usize,
    #[serde(rename = "@isDefault")]
    pub is_default: Option<bool>,
    #[serde(rename = "ServiceName", default)]
    pub service_names: Vec<LocalizedName>,
    #[serde(rename = "ServiceDescription")]
    pub service_descriptions: Option<Vec<LocalizedName>>,
    #[serde(rename = "RequestedAttribute", default)]
    pub request_attributes: Vec<RequestedAttribute>,
}

impl ToXml for AttributeConsumingService {
    fn write_xml<W: Write>(&self, writer: &mut Writer<W>) -> io::Result<()> {
        let index = self.index.to_string();
        let is_default = self.is_default.map(|is_default| is_default.to_string());

        writer
            .create_element(NAME)
            .with_attribute(("index", index.as_str()))
            .with_attributes(is_default.as_deref().map(|v| ("isDefault", v)))
            .write_inner_content(|writer| {
                for name in &self.service_names {
                    name.write_xml(writer, "md:ServiceName")?;
                }

                if let Some(service_descriptions) = &self.service_descriptions {
                    for name in service_descriptions {
                        name.write_xml(writer, "md:ServiceDescription")?;
                    }
                }
                for request_attributes in &self.request_attributes {
                    request_attributes.write_xml(writer)?;
                }
                Ok(())
            })?;
        Ok(())
    }
}

const REQUESTED_ATTRIBUTE_NAME: &str = "md:RequestedAttribute";

#[derive(Clone, Debug, Deserialize, Hash, Eq, PartialEq, Ord, PartialOrd)]
pub struct RequestedAttribute {
    #[serde(rename = "@FriendlyName")]
    pub friendly_name: Option<String>,
    #[serde(rename = "@Name")]
    pub name: String,
    #[serde(rename = "@NameFormat")]
    pub name_format: Option<String>,
    #[serde(rename = "AttributeValue")]
    pub values: Option<Vec<AttributeValue>>,
    #[serde(rename = "@isRequired")]
    pub is_required: Option<bool>,
}

impl ToXml for RequestedAttribute {
    fn write_xml<W: Write>(&self, writer: &mut Writer<W>) -> io::Result<()> {
        let is_required = self.is_required.map(|is_required| is_required.to_string());

        writer
            .create_element(REQUESTED_ATTRIBUTE_NAME)
            .with_attribute(("Name", self.name.as_str()))
            .with_attributes(self.name_format.as_deref().map(|v| ("NameFormat", v)))
            .with_attributes(self.friendly_name.as_deref().map(|v| ("FriendlyName", v)))
            .with_attributes(is_required.as_deref().map(|v| ("isRequired", v)))
            .write_inner_content(|writer| {
                if let Some(values) = &self.values {
                    for value in values {
                        value.write_xml(writer)?;
                    }
                }
                Ok(())
            })?;
        Ok(())
    }
}
