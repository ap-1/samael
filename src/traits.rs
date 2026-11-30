use quick_xml::events::{BytesDecl, Event};
use quick_xml::Writer;
use std::io::{self, Write};

pub trait ToXml {
    fn write_xml<W: Write>(&self, writer: &mut Writer<W>) -> io::Result<()>;

    /// Serialize the data structure as XML into the I/O stream.
    fn to_writer(&self, writer: impl Write) -> io::Result<()> {
        let mut writer = Writer::new(writer);
        writer.write_event(Event::Decl(BytesDecl::new("1.0", Some("UTF-8"), None)))?;
        self.write_xml(&mut writer)
    }

    /// Serialize the data structure as an XML byte vector.
    fn to_vec(&self) -> io::Result<Vec<u8>> {
        let mut buf = Vec::new();
        self.to_writer(&mut buf)?;
        Ok(buf)
    }

    /// Serialize the data structure as a String of XML.
    fn to_string(&self) -> io::Result<String> {
        String::from_utf8(self.to_vec()?).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
    }
}
