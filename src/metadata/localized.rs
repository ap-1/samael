use quick_xml::events::BytesText;
use quick_xml::Writer;
use serde::Deserialize;
use std::io::{self, Write};

#[derive(Clone, Debug, Deserialize, Hash, Eq, PartialEq, Ord, PartialOrd)]
pub struct LocalizedName {
    #[serde(rename = "@xml:lang")]
    #[serde(alias = "@lang")]
    pub lang: Option<String>,
    #[serde(rename = "$value")]
    pub value: String,
}

impl LocalizedName {
    pub fn write_xml<W: Write>(
        &self,
        writer: &mut Writer<W>,
        element_name: &str,
    ) -> io::Result<()> {
        writer
            .create_element(element_name)
            .with_attributes(self.lang.as_deref().map(|lang| ("xml:lang", lang)))
            .write_text_content(BytesText::new(&self.value))?;
        Ok(())
    }
}

#[derive(Clone, Debug, Deserialize, Hash, Eq, PartialEq, Ord, PartialOrd)]
pub struct LocalizedUri {
    #[serde(rename = "@xml:lang")]
    #[serde(alias = "@lang")]
    pub lang: Option<String>,
    #[serde(rename = "$value")]
    pub value: String,
}

impl LocalizedUri {
    pub fn write_xml<W: Write>(
        &self,
        writer: &mut Writer<W>,
        element_name: &str,
    ) -> io::Result<()> {
        writer
            .create_element(element_name)
            .with_attributes(self.lang.as_deref().map(|lang| ("xml:lang", lang)))
            .write_text_content(BytesText::new(&self.value))?;
        Ok(())
    }
}

#[cfg(test)]
mod localized_tests {
    use super::*;

    #[test]
    fn write_xml_escapes_value() {
        let name = LocalizedName {
            lang: Some("en".to_string()),
            value: "Texas A&M <University>".to_string(),
        };
        let mut writer = Writer::new(Vec::new());
        name.write_xml(&mut writer, "md:OrganizationName").unwrap();

        let xml = String::from_utf8(writer.into_inner()).unwrap();
        let reparsed_name: LocalizedName = quick_xml::de::from_str(&xml).unwrap();
        assert_eq!(reparsed_name, name);

        let uri = LocalizedUri {
            lang: Some("en".to_string()),
            value: "https://example.org/?a=1&b=2".to_string(),
        };
        let mut writer = Writer::new(Vec::new());
        uri.write_xml(&mut writer, "md:OrganizationURL").unwrap();

        let xml = String::from_utf8(writer.into_inner()).unwrap();
        let reparsed_uri: LocalizedUri = quick_xml::de::from_str(&xml).unwrap();
        assert_eq!(reparsed_uri, uri);
    }
}
