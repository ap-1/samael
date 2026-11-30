use crate::metadata::{LocalizedName, LocalizedUri};
use quick_xml::events::{BytesEnd, BytesStart, BytesText, Event};
use quick_xml::Writer;
use serde::Deserialize;
use std::io::Cursor;

const NAME: &str = "mdui:UIInfo";

#[derive(Clone, Debug, Default, Hash, Eq, PartialEq, Ord, PartialOrd)]
pub struct UiInfo {
    pub display_names: Option<Vec<LocalizedName>>,
    pub descriptions: Option<Vec<LocalizedName>>,
    pub keywords: Option<Vec<LocalizedName>>,
    pub logos: Option<Vec<Logo>>,
    pub information_urls: Option<Vec<LocalizedUri>>,
    pub privacy_statement_urls: Option<Vec<LocalizedUri>>,
}

// derived Vec fields would reject interleaved children
impl<'de> serde::Deserialize<'de> for UiInfo {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        use serde::de::{self, MapAccess, Visitor};
        use std::fmt;

        struct UiInfoVisitor;

        impl<'de> Visitor<'de> for UiInfoVisitor {
            type Value = UiInfo;

            fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
                formatter.write_str("UIInfo element")
            }

            fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
            where
                A: MapAccess<'de>,
            {
                let mut display_names: Option<Vec<LocalizedName>> = None;
                let mut descriptions: Option<Vec<LocalizedName>> = None;
                let mut keywords: Option<Vec<LocalizedName>> = None;
                let mut logos: Option<Vec<Logo>> = None;
                let mut information_urls: Option<Vec<LocalizedUri>> = None;
                let mut privacy_statement_urls: Option<Vec<LocalizedUri>> = None;

                while let Some(key) = map.next_key::<String>()? {
                    match key.as_str() {
                        "DisplayName" => {
                            let val: LocalizedName = map.next_value()?;
                            display_names.get_or_insert_with(Vec::new).push(val);
                        }
                        "Description" => {
                            let val: LocalizedName = map.next_value()?;
                            descriptions.get_or_insert_with(Vec::new).push(val);
                        }
                        "Keywords" => {
                            let val: LocalizedName = map.next_value()?;
                            keywords.get_or_insert_with(Vec::new).push(val);
                        }
                        "Logo" => {
                            let val: Logo = map.next_value()?;
                            logos.get_or_insert_with(Vec::new).push(val);
                        }
                        "InformationURL" => {
                            let val: LocalizedUri = map.next_value()?;
                            information_urls.get_or_insert_with(Vec::new).push(val);
                        }
                        "PrivacyStatementURL" => {
                            let val: LocalizedUri = map.next_value()?;
                            privacy_statement_urls
                                .get_or_insert_with(Vec::new)
                                .push(val);
                        }
                        _ => {
                            map.next_value::<de::IgnoredAny>()?;
                        }
                    }
                }

                Ok(UiInfo {
                    display_names,
                    descriptions,
                    keywords,
                    logos,
                    information_urls,
                    privacy_statement_urls,
                })
            }
        }

        deserializer.deserialize_map(UiInfoVisitor)
    }
}

impl TryFrom<UiInfo> for Event<'_> {
    type Error = Box<dyn std::error::Error>;

    fn try_from(value: UiInfo) -> Result<Self, Self::Error> {
        (&value).try_into()
    }
}

impl TryFrom<&UiInfo> for Event<'_> {
    type Error = Box<dyn std::error::Error>;

    fn try_from(value: &UiInfo) -> Result<Self, Self::Error> {
        let mut write_buf = Vec::new();
        let mut writer = Writer::new(Cursor::new(&mut write_buf));
        writer.write_event(Event::Start(BytesStart::new(NAME)))?;

        if let Some(display_names) = &value.display_names {
            for name in display_names {
                writer.write_event(name.to_xml("mdui:DisplayName")?)?;
            }
        }

        if let Some(descriptions) = &value.descriptions {
            for description in descriptions {
                writer.write_event(description.to_xml("mdui:Description")?)?;
            }
        }

        if let Some(keywords) = &value.keywords {
            for keyword in keywords {
                writer.write_event(keyword.to_xml("mdui:Keywords")?)?;
            }
        }

        if let Some(logos) = &value.logos {
            for logo in logos {
                let event: Event<'_> = logo.try_into()?;
                writer.write_event(event)?;
            }
        }

        if let Some(information_urls) = &value.information_urls {
            for url in information_urls {
                writer.write_event(url.to_xml("mdui:InformationURL")?)?;
            }
        }

        if let Some(privacy_statement_urls) = &value.privacy_statement_urls {
            for url in privacy_statement_urls {
                writer.write_event(url.to_xml("mdui:PrivacyStatementURL")?)?;
            }
        }

        writer.write_event(Event::End(BytesEnd::new(NAME)))?;
        Ok(Event::Text(BytesText::from_escaped(String::from_utf8(
            write_buf,
        )?)))
    }
}

const LOGO_NAME: &str = "mdui:Logo";

#[derive(Clone, Debug, Deserialize, Hash, Eq, PartialEq, Ord, PartialOrd)]
pub struct Logo {
    #[serde(rename = "@height")]
    pub height: usize,
    #[serde(rename = "@width")]
    pub width: usize,
    #[serde(rename = "@xml:lang")]
    #[serde(alias = "@lang")]
    pub lang: Option<String>,
    #[serde(rename = "$value")]
    pub value: String,
}

impl TryFrom<Logo> for Event<'_> {
    type Error = Box<dyn std::error::Error>;

    fn try_from(value: Logo) -> Result<Self, Self::Error> {
        (&value).try_into()
    }
}

impl TryFrom<&Logo> for Event<'_> {
    type Error = Box<dyn std::error::Error>;

    fn try_from(value: &Logo) -> Result<Self, Self::Error> {
        let mut write_buf = Vec::new();
        let mut writer = Writer::new(Cursor::new(&mut write_buf));
        let mut root = BytesStart::new(LOGO_NAME);
        root.push_attribute(("height", value.height.to_string().as_ref()));
        root.push_attribute(("width", value.width.to_string().as_ref()));
        if let Some(lang) = &value.lang {
            root.push_attribute(("xml:lang", lang.as_ref()));
        }
        writer.write_event(Event::Start(root))?;
        writer.write_event(Event::Text(BytesText::new(&value.value)))?;
        writer.write_event(Event::End(BytesEnd::new(LOGO_NAME)))?;
        Ok(Event::Text(BytesText::from_escaped(String::from_utf8(
            write_buf,
        )?)))
    }
}

#[cfg(test)]
mod ui_info_tests {
    use crate::metadata::EntityDescriptor;
    use crate::traits::ToXml;

    #[test]
    fn test_idp_entity_descriptor_with_interleaved_ui_info() {
        let xml = r#"<md:EntityDescriptor xmlns:md="urn:oasis:names:tc:SAML:2.0:metadata" xmlns:mdui="urn:oasis:names:tc:SAML:metadata:ui" entityID="https://idp.example.org/idp">
  <md:IDPSSODescriptor protocolSupportEnumeration="urn:oasis:names:tc:SAML:2.0:protocol">
    <md:Extensions>
      <mdui:UIInfo>
        <mdui:DisplayName xml:lang="en">Example University</mdui:DisplayName>
        <mdui:Description xml:lang="en">Sign in to Example University</mdui:Description>
        <mdui:DisplayName xml:lang="de">Beispieluniversität</mdui:DisplayName>
        <mdui:Description xml:lang="de">Anmeldung an der Beispieluniversität</mdui:Description>
        <other:Unknown xmlns:other="urn:example:other"><other:Child/></other:Unknown>
        <mdui:Logo height="60" width="80" xml:lang="en">https://example.org/logo.png?size=small&amp;format=png</mdui:Logo>
      </mdui:UIInfo>
    </md:Extensions>
    <md:SingleSignOnService Binding="urn:oasis:names:tc:SAML:2.0:bindings:HTTP-Redirect" Location="https://idp.example.org/SSO"/>
  </md:IDPSSODescriptor>
</md:EntityDescriptor>"#;

        let entity_descriptor: EntityDescriptor = xml.parse().unwrap();
        let idp_sso_descriptors = entity_descriptor
            .idp_sso_descriptors
            .as_ref()
            .expect("idp_sso_descriptors should be Some");
        let ui_info = idp_sso_descriptors[0]
            .extensions
            .as_ref()
            .and_then(|extensions| extensions.ui_info.as_ref())
            .expect("ui_info should be Some");
        assert_eq!(ui_info.display_names.as_ref().map(Vec::len), Some(2));
        assert_eq!(ui_info.descriptions.as_ref().map(Vec::len), Some(2));
        assert_eq!(ui_info.logos.as_ref().map(Vec::len), Some(1));

        let output_xml = entity_descriptor.to_string().unwrap();
        let reparsed_entity_descriptor: EntityDescriptor = output_xml.parse().unwrap();
        assert_eq!(reparsed_entity_descriptor, entity_descriptor);
    }
}
