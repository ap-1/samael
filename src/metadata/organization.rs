use crate::metadata::{LocalizedName, LocalizedUri};
use crate::traits::ToXml;
use quick_xml::Writer;
use serde::Deserialize;
use std::io::{self, Write};

const NAME: &str = "md:Organization";

#[derive(Clone, Debug, Deserialize, Default, Hash, Eq, PartialEq, Ord, PartialOrd)]
pub struct Organization {
    #[serde(rename = "OrganizationName")]
    pub organization_names: Option<Vec<LocalizedName>>,
    #[serde(rename = "OrganizationDisplayName")]
    pub organization_display_names: Option<Vec<LocalizedName>>,
    #[serde(rename = "md:OrganizationURL")]
    pub organization_urls: Option<Vec<LocalizedUri>>,
}

impl ToXml for Organization {
    fn write_xml<W: Write>(&self, writer: &mut Writer<W>) -> io::Result<()> {
        writer.create_element(NAME).write_inner_content(|writer| {
            if let Some(organization_names) = &self.organization_names {
                for name in organization_names {
                    name.write_xml(writer, "md:OrganizationName")?;
                }
            }
            if let Some(organization_display_names) = &self.organization_display_names {
                for name in organization_display_names {
                    name.write_xml(writer, "md:OrganizationDisplayName")?;
                }
            }
            if let Some(organization_urls) = &self.organization_urls {
                for url in organization_urls {
                    url.write_xml(writer, "md:OrganizationURL")?;
                }
            }
            Ok(())
        })?;
        Ok(())
    }
}
