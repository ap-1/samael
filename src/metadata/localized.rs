use quick_xml::events::{BytesEnd, BytesStart, BytesText, Event};
use quick_xml::Writer;
use serde::Deserialize;
use std::io::Cursor;

#[derive(Clone, Debug, Deserialize, Hash, Eq, PartialEq, Ord, PartialOrd)]
pub struct LocalizedName {
    #[serde(rename = "@xml:lang")]
    #[serde(alias = "@lang")]
    pub lang: Option<String>,
    #[serde(rename = "$value")]
    pub value: String,
}

impl LocalizedName {
    pub fn to_xml(&self, element_name: &str) -> Result<Event, Box<dyn std::error::Error>> {
        let mut write_buf = Vec::new();
        let mut writer = Writer::new(Cursor::new(&mut write_buf));
        let mut root = BytesStart::new(element_name);
        if let Some(x) = &self.lang {
            root.push_attribute(("xml:lang", x.as_ref()));
        }
        writer.write_event(Event::Start(root))?;
        writer.write_event(Event::Text(BytesText::new(&self.value)))?;
        writer.write_event(Event::End(BytesEnd::new(element_name)))?;
        Ok(Event::Text(BytesText::from_escaped(String::from_utf8(
            write_buf,
        )?)))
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
    pub fn to_xml(&self, element_name: &str) -> Result<Event, Box<dyn std::error::Error>> {
        let mut write_buf = Vec::new();
        let mut writer = Writer::new(Cursor::new(&mut write_buf));
        let mut root = BytesStart::new(element_name);
        if let Some(x) = &self.lang {
            root.push_attribute(("xml:lang", x.as_ref()));
        }
        writer.write_event(Event::Start(root))?;
        writer.write_event(Event::Text(BytesText::new(&self.value)))?;
        writer.write_event(Event::End(BytesEnd::new(element_name)))?;
        Ok(Event::Text(BytesText::from_escaped(String::from_utf8(
            write_buf,
        )?)))
    }
}

#[cfg(test)]
mod localized_tests {
    use super::*;

    #[test]
    fn to_xml_escapes_value() {
        let name = LocalizedName {
            lang: Some("en".to_string()),
            value: "Texas A&M <University>".to_string(),
        };
        let Event::Text(xml) = name.to_xml("md:OrganizationName").unwrap() else {
            panic!("to_xml should return a text event");
        };
        let reparsed_name: LocalizedName =
            quick_xml::de::from_str(std::str::from_utf8(&xml).unwrap()).unwrap();
        assert_eq!(reparsed_name, name);

        let uri = LocalizedUri {
            lang: Some("en".to_string()),
            value: "https://example.org/?a=1&b=2".to_string(),
        };
        let Event::Text(xml) = uri.to_xml("md:OrganizationURL").unwrap() else {
            panic!("to_xml should return a text event");
        };
        let reparsed_uri: LocalizedUri =
            quick_xml::de::from_str(std::str::from_utf8(&xml).unwrap()).unwrap();
        assert_eq!(reparsed_uri, uri);
    }
}
