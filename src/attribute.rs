use crate::schema::NameID;
use crate::traits::ToXml;
use quick_xml::events::BytesText;
use quick_xml::Writer;
use serde::{Deserialize, Deserializer};
use std::fmt::Debug;
use std::io::{self, Write};

const ATTRIBUTE_VALUE_NAME: &str = "saml2:AttributeValue";

#[derive(Clone, Debug, Deserialize, Hash, Eq, PartialEq, Ord, PartialOrd)]
pub struct AttributeValue {
    #[serde(rename = "@xsi:type")]
    #[serde(alias = "@type")]
    pub attribute_type: Option<String>,
    #[serde(rename = "$value", default, deserialize_with = "deserialize_value")]
    pub value: Option<String>,
}

#[derive(Deserialize)]
enum ValueContent {
    #[serde(rename = "$text")]
    Text(String),
    NameID(NameID),
}

fn deserialize_value<'de, D>(deserializer: D) -> Result<Option<String>, D::Error>
where
    D: Deserializer<'de>,
{
    let content = Option::<ValueContent>::deserialize(deserializer)?;

    Ok(content.map(|content| match content {
        ValueContent::Text(text) => text,
        ValueContent::NameID(name_id) => name_id.value,
    }))
}

impl AttributeValue {
    fn schema() -> Vec<(&'static str, &'static str)> {
        vec![
            ("xmlns:xs", "http://www.w3.org/2001/XMLSchema"),
            ("xmlns:xsi", "http://www.w3.org/2001/XMLSchema-instance"),
        ]
    }
}

impl ToXml for AttributeValue {
    fn write_xml<W: Write>(&self, writer: &mut Writer<W>) -> io::Result<()> {
        writer
            .create_element(ATTRIBUTE_VALUE_NAME)
            .with_attributes(AttributeValue::schema())
            .with_attributes(self.attribute_type.as_deref().map(|typ| ("xsi:type", typ)))
            .write_text_content(BytesText::new(self.value.as_deref().unwrap_or_default()))?;
        Ok(())
    }
}

#[derive(Clone, Debug, Deserialize, Hash, Eq, PartialEq, Ord, PartialOrd)]
pub struct Attribute {
    #[serde(rename = "@FriendlyName")]
    pub friendly_name: Option<String>,
    #[serde(rename = "@Name")]
    pub name: Option<String>,
    #[serde(rename = "@NameFormat")]
    pub name_format: Option<String>,
    #[serde(rename = "AttributeValue", default)]
    pub values: Vec<AttributeValue>,
}

impl Attribute {
    fn name() -> &'static str {
        "saml2:Attribute"
    }
}

impl ToXml for Attribute {
    fn write_xml<W: Write>(&self, writer: &mut Writer<W>) -> io::Result<()> {
        writer
            .create_element(Attribute::name())
            .with_attributes(self.name.as_deref().map(|name| ("Name", name)))
            .with_attributes(
                self.name_format
                    .as_deref()
                    .map(|format| ("NameFormat", format)),
            )
            .with_attributes(
                self.friendly_name
                    .as_deref()
                    .map(|name| ("FriendlyName", name)),
            )
            .write_inner_content(|writer| {
                for val in &self.values {
                    val.write_xml(writer)?;
                }
                Ok(())
            })?;
        Ok(())
    }
}

#[cfg(test)]
mod attribute_tests {
    use super::*;

    #[test]
    fn test_attribute_value_with_markup() {
        let attribute = Attribute {
            friendly_name: None,
            name: Some("urn:oid:2.16.840.1.113730.3.1.241".to_string()),
            name_format: None,
            values: vec![AttributeValue {
                attribute_type: None,
                value: Some("Bob</saml2:AttributeValue><saml2:AttributeValue>admin".to_string()),
            }],
        };

        let reparsed_attribute: Attribute =
            quick_xml::de::from_str(&attribute.to_string().unwrap()).unwrap();
        assert_eq!(reparsed_attribute, attribute);
    }

    #[test]
    fn test_attribute_value_name_id() {
        let xml = r#"<saml2:Attribute xmlns:saml2="urn:oasis:names:tc:SAML:2.0:assertion" FriendlyName="eduPersonTargetedID" Name="urn:oid:1.3.6.1.4.1.5923.1.1.1.10" NameFormat="urn:oasis:names:tc:SAML:2.0:attrname-format:uri"><saml2:AttributeValue><saml2:NameID Format="urn:oasis:names:tc:SAML:2.0:nameid-format:persistent" NameQualifier="urn:mace:incommon:duke.edu" SPNameQualifier="https://sp.example.org">YmFzZTY0aWQ=</saml2:NameID></saml2:AttributeValue></saml2:Attribute>"#;

        let attribute: Attribute = quick_xml::de::from_str(xml).unwrap();

        assert_eq!(attribute.values.len(), 1);
        assert_eq!(attribute.values[0].value.as_deref(), Some("YmFzZTY0aWQ="));
    }
}
