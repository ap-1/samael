use crate::metadata::UiInfo;
use crate::traits::ToXml;
use quick_xml::Writer;
use serde::Deserialize;
use std::io::{self, Write};

const NAME: &str = "md:Extensions";

#[derive(Clone, Debug, Deserialize, Default, Hash, Eq, PartialEq, Ord, PartialOrd)]
pub struct Extensions {
    #[serde(rename = "UIInfo")]
    pub ui_info: Option<UiInfo>,
}

impl ToXml for Extensions {
    fn write_xml<W: Write>(&self, writer: &mut Writer<W>) -> io::Result<()> {
        if let Some(ui_info) = &self.ui_info {
            writer
                .create_element(NAME)
                .write_inner_content(|writer| ui_info.write_xml(writer))?;
        }

        Ok(())
    }
}
