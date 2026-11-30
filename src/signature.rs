use crate::crypto::CertificateDer;
use crate::key_info::{KeyInfo, X509Data};
use crate::traits::ToXml;
use base64::{engine::general_purpose, Engine as _};
use quick_xml::events::BytesText;
use quick_xml::Writer;
use serde::Deserialize;
use std::io::{self, Write};
use std::str::FromStr;

const NAME: &str = "ds:Signature";
const SCHEMA: (&str, &str) = ("xmlns:ds", "http://www.w3.org/2000/09/xmldsig#");

#[derive(Clone, Debug, Deserialize, Hash, Eq, PartialEq, Ord, PartialOrd)]
pub struct Signature {
    #[serde(rename = "@Id")]
    pub id: Option<String>,
    #[serde(rename = "SignedInfo")]
    pub signed_info: SignedInfo,
    #[serde(rename = "SignatureValue")]
    pub signature_value: SignatureValue,
    #[serde(rename = "KeyInfo")]
    pub key_info: Option<Vec<KeyInfo>>,
}

impl Signature {
    pub fn template(ref_id: &str, x509_cert_der: &CertificateDer) -> Self {
        Signature {
            id: None,
            signed_info: SignedInfo {
                id: None,
                canonicalization_method: CanonicalizationMethod {
                    algorithm: "http://www.w3.org/2001/10/xml-exc-c14n#".to_string(),
                },
                signature_method: SignatureMethod {
                    algorithm: SignatureAlgorithm::RsaSha256,
                    hmac_output_length: None,
                },
                reference: vec![Reference {
                    transforms: Some(Transforms {
                        transforms: vec![
                            Transform {
                                algorithm: "http://www.w3.org/2000/09/xmldsig#enveloped-signature"
                                    .to_string(),
                                xpath: None,
                            },
                            Transform {
                                algorithm: "http://www.w3.org/2001/10/xml-exc-c14n#".to_string(),
                                xpath: None,
                            },
                        ],
                    }),
                    digest_method: DigestMethod {
                        algorithm: DigestAlgorithm::Sha1,
                    },
                    digest_value: Some(DigestValue {
                        base64_content: Some("".to_string()),
                    }),
                    uri: Some(format!("#{}", ref_id)),
                    reference_type: None,
                    id: None,
                }],
            },
            signature_value: SignatureValue {
                id: None,
                base64_content: Some("".to_string()),
            },
            key_info: Some(vec![KeyInfo {
                id: None,
                x509_data: Some(X509Data {
                    certificates: vec![crate::crypto::mime_encode_x509_cert(x509_cert_der)],
                }),
            }]),
        }
    }

    pub fn add_key_info(&mut self, public_cert_der: &CertificateDer) -> &mut Self {
        self.key_info.get_or_insert(Vec::new()).push(KeyInfo {
            id: None,
            x509_data: Some(X509Data {
                certificates: vec![general_purpose::STANDARD.encode(public_cert_der.der_data())],
            }),
        });
        self
    }
}

impl ToXml for Signature {
    fn write_xml<W: Write>(&self, writer: &mut Writer<W>) -> io::Result<()> {
        writer
            .create_element(NAME)
            .with_attribute(SCHEMA)
            .with_attributes(self.id.as_deref().map(|id| ("Id", id)))
            .write_inner_content(|writer| {
                self.signed_info.write_xml(writer)?;
                self.signature_value.write_xml(writer)?;
                if let Some(key_infos) = &self.key_info {
                    for key_info in key_infos {
                        key_info.write_xml(writer)?;
                    }
                }
                Ok(())
            })?;
        Ok(())
    }
}

const SIGNATURE_VALUE_NAME: &str = "ds:SignatureValue";

#[derive(Clone, Debug, Deserialize, Hash, Eq, PartialEq, Ord, PartialOrd)]
pub struct SignatureValue {
    #[serde(rename = "@Id")]
    pub id: Option<String>,
    #[serde(rename = "$value")]
    pub base64_content: Option<String>,
}

impl ToXml for SignatureValue {
    fn write_xml<W: Write>(&self, writer: &mut Writer<W>) -> io::Result<()> {
        writer
            .create_element(SIGNATURE_VALUE_NAME)
            .with_attributes(self.id.as_deref().map(|id| ("Id", id)))
            .write_text_content(BytesText::new(
                self.base64_content.as_deref().unwrap_or_default(),
            ))?;
        Ok(())
    }
}

const SIGNED_INFO_NAME: &str = "ds:SignedInfo";

#[derive(Clone, Debug, Deserialize, Hash, Eq, PartialEq, Ord, PartialOrd)]
pub struct SignedInfo {
    #[serde(rename = "@Id")]
    pub id: Option<String>,
    #[serde(rename = "CanonicalizationMethod")]
    pub canonicalization_method: CanonicalizationMethod,
    #[serde(rename = "SignatureMethod")]
    pub signature_method: SignatureMethod,
    #[serde(rename = "Reference")]
    pub reference: Vec<Reference>,
}

impl ToXml for SignedInfo {
    fn write_xml<W: Write>(&self, writer: &mut Writer<W>) -> io::Result<()> {
        writer
            .create_element(SIGNED_INFO_NAME)
            .with_attributes(self.id.as_deref().map(|id| ("Id", id)))
            .write_inner_content(|writer| {
                self.canonicalization_method.write_xml(writer)?;
                self.signature_method.write_xml(writer)?;
                for reference in &self.reference {
                    reference.write_xml(writer)?;
                }
                Ok(())
            })?;
        Ok(())
    }
}

const CANONICALIZATION_METHOD: &str = "ds:CanonicalizationMethod";

#[derive(Clone, Debug, Deserialize, Hash, Eq, PartialEq, Ord, PartialOrd)]
pub struct CanonicalizationMethod {
    #[serde(rename = "@Algorithm")]
    pub algorithm: String,
}

impl ToXml for CanonicalizationMethod {
    fn write_xml<W: Write>(&self, writer: &mut Writer<W>) -> io::Result<()> {
        writer
            .create_element(CANONICALIZATION_METHOD)
            .with_attribute(("Algorithm", self.algorithm.as_str()))
            .write_empty()?;
        Ok(())
    }
}

const SIGNATURE_METHOD_NAME: &str = "ds:SignatureMethod";
const HMAC_OUTPUT_LENGTH_NAME: &str = "ds:HMACOutputLength";

#[derive(Clone, Debug, Deserialize, Hash, Eq, PartialEq, Ord, PartialOrd)]
pub struct SignatureMethod {
    #[serde(rename = "@Algorithm")]
    pub algorithm: SignatureAlgorithm,
    #[serde(rename = "@ds:HMACOutputLength")]
    #[serde(alias = "@HMACOutputLength")]
    pub hmac_output_length: Option<usize>,
}

impl ToXml for SignatureMethod {
    fn write_xml<W: Write>(&self, writer: &mut Writer<W>) -> io::Result<()> {
        let root = writer
            .create_element(SIGNATURE_METHOD_NAME)
            .with_attribute(("Algorithm", self.algorithm.value()));

        if let Some(hmac_output_length) = &self.hmac_output_length {
            let hmac_output_length = hmac_output_length.to_string();
            root.write_inner_content(|writer| {
                writer
                    .create_element(HMAC_OUTPUT_LENGTH_NAME)
                    .write_text_content(BytesText::new(&hmac_output_length))?;
                Ok(())
            })?;
        } else {
            root.write_empty()?;
        }

        Ok(())
    }
}

#[derive(Clone, Debug, Deserialize, Hash, Eq, PartialEq, Ord, PartialOrd)]
pub enum SignatureAlgorithm {
    #[serde(rename = "http://www.w3.org/2001/04/xmldsig-more#rsa-sha256")]
    RsaSha256,
    #[serde(rename = "http://www.w3.org/2007/05/xmldsig-more#sha256-rsa-MGF1")]
    Sha256RsaMGF1,
    #[serde(rename = "http://www.w3.org/2001/04/xmldsig-more#ecdsa-sha256")]
    EcdsaSha256,
    #[serde(untagged)]
    Unsupported(String),
}

impl FromStr for SignatureAlgorithm {
    type Err = Box<dyn std::error::Error>;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(match s {
            "http://www.w3.org/2001/04/xmldsig-more#rsa-sha256" => SignatureAlgorithm::RsaSha256,
            "http://www.w3.org/2007/05/xmldsig-more#sha256-rsa-MGF1" => {
                SignatureAlgorithm::Sha256RsaMGF1
            }
            "http://www.w3.org/2001/04/xmldsig-more#ecdsa-sha256" => {
                SignatureAlgorithm::EcdsaSha256
            }
            i => SignatureAlgorithm::Unsupported(i.to_string()),
        })
    }
}

impl SignatureAlgorithm {
    const RSA_SHA256: &'static str = "http://www.w3.org/2001/04/xmldsig-more#rsa-sha256";
    const SHA256_RSA_MGF1: &'static str = "http://www.w3.org/2007/05/xmldsig-more#sha256-rsa-MGF1";
    const SHA256_ECDSA: &'static str = "http://www.w3.org/2001/04/xmldsig-more#ecdsa-sha256";

    pub fn value(&self) -> &str {
        match self {
            SignatureAlgorithm::RsaSha256 => Self::RSA_SHA256,
            SignatureAlgorithm::Sha256RsaMGF1 => Self::SHA256_RSA_MGF1,
            SignatureAlgorithm::EcdsaSha256 => Self::SHA256_ECDSA,
            SignatureAlgorithm::Unsupported(algo) => algo,
        }
    }
}

const TRANSFORMS_NAME: &str = "ds:Transforms";
const TRANSFORM_NAME: &str = "ds:Transform";
const XPATH_NAME: &str = "ds:XPath";

#[derive(Clone, Debug, Deserialize, Hash, Eq, PartialEq, Ord, PartialOrd)]
pub struct Transform {
    #[serde(rename = "@Algorithm")]
    pub algorithm: String,
    #[serde(rename = "@ds:XPath")]
    #[serde(alias = "@XPath")]
    pub xpath: Option<String>,
}

impl ToXml for Transform {
    fn write_xml<W: Write>(&self, writer: &mut Writer<W>) -> io::Result<()> {
        let root = writer
            .create_element(TRANSFORM_NAME)
            .with_attribute(("Algorithm", self.algorithm.as_str()));

        if let Some(xpath) = &self.xpath {
            root.write_inner_content(|writer| {
                writer
                    .create_element(XPATH_NAME)
                    .write_text_content(BytesText::new(xpath))?;
                Ok(())
            })?;
        } else {
            root.write_empty()?;
        }

        Ok(())
    }
}

#[derive(Clone, Debug, Deserialize, Hash, Eq, PartialEq, Ord, PartialOrd)]
pub struct Transforms {
    #[serde(rename = "Transform")]
    pub transforms: Vec<Transform>,
}

impl ToXml for Transforms {
    fn write_xml<W: Write>(&self, writer: &mut Writer<W>) -> io::Result<()> {
        writer
            .create_element(TRANSFORMS_NAME)
            .write_inner_content(|writer| {
                for transform in &self.transforms {
                    transform.write_xml(writer)?;
                }
                Ok(())
            })?;
        Ok(())
    }
}

const DIGEST_METHOD: &str = "ds:DigestMethod";

#[derive(Clone, Debug, Deserialize, Hash, Eq, PartialEq, Ord, PartialOrd)]
pub struct DigestMethod {
    #[serde(rename = "@Algorithm")]
    pub algorithm: DigestAlgorithm,
}

impl ToXml for DigestMethod {
    fn write_xml<W: Write>(&self, writer: &mut Writer<W>) -> io::Result<()> {
        writer
            .create_element(DIGEST_METHOD)
            .with_attribute(("Algorithm", self.algorithm.value()))
            .write_empty()?;
        Ok(())
    }
}

#[derive(Clone, Debug, Deserialize, Hash, Eq, PartialEq, Ord, PartialOrd)]
pub enum DigestAlgorithm {
    #[serde(rename = "http://www.w3.org/2000/09/xmldsig#sha1")]
    Sha1,
    #[serde(rename = "http://www.w3.org/2001/04/xmlenc#sha256")]
    Sha256,
    #[serde(untagged)]
    Unsupported(String),
}

impl DigestAlgorithm {
    const SHA1: &'static str = "http://www.w3.org/2000/09/xmldsig#sha1";
    const SHA256: &'static str = "http://www.w3.org/2001/04/xmlenc#sha256";

    pub fn value(&self) -> &str {
        match self {
            DigestAlgorithm::Sha1 => Self::SHA1,
            DigestAlgorithm::Sha256 => Self::SHA256,
            DigestAlgorithm::Unsupported(algo) => algo,
        }
    }
}

const DIGEST_VALUE_NAME: &str = "ds:DigestValue";

#[derive(Clone, Debug, Deserialize, Hash, Eq, PartialEq, Ord, PartialOrd)]
pub struct DigestValue {
    #[serde(rename = "$value")]
    pub base64_content: Option<String>,
}
impl ToXml for DigestValue {
    fn write_xml<W: Write>(&self, writer: &mut Writer<W>) -> io::Result<()> {
        writer
            .create_element(DIGEST_VALUE_NAME)
            .write_text_content(BytesText::new(
                self.base64_content.as_deref().unwrap_or_default(),
            ))?;
        Ok(())
    }
}

const REFERENCE_NAME: &str = "ds:Reference";

#[derive(Clone, Debug, Deserialize, Hash, Eq, PartialEq, Ord, PartialOrd)]
pub struct Reference {
    #[serde(rename = "Transforms")]
    pub transforms: Option<Transforms>,
    #[serde(rename = "DigestMethod")]
    pub digest_method: DigestMethod,
    #[serde(rename = "DigestValue")]
    pub digest_value: Option<DigestValue>,

    #[serde(rename = "@URI")]
    pub uri: Option<String>,
    #[serde(rename = "@Type")]
    pub reference_type: Option<String>,
    #[serde(rename = "@Id")]
    pub id: Option<String>,
}

impl ToXml for Reference {
    fn write_xml<W: Write>(&self, writer: &mut Writer<W>) -> io::Result<()> {
        writer
            .create_element(REFERENCE_NAME)
            .with_attributes(self.id.as_deref().map(|id| ("Id", id)))
            .with_attributes(self.uri.as_deref().map(|uri| ("URI", uri)))
            .with_attributes(
                self.reference_type
                    .as_deref()
                    .map(|reference_type| ("Type", reference_type)),
            )
            .write_inner_content(|writer| {
                if let Some(transforms) = &self.transforms {
                    transforms.write_xml(writer)?;
                }

                self.digest_method.write_xml(writer)?;
                if let Some(digest_value) = &self.digest_value {
                    digest_value.write_xml(writer)?;
                }
                Ok(())
            })?;
        Ok(())
    }
}

#[cfg(test)]
mod test {
    use crate::traits::ToXml;

    use super::*;

    #[test]
    pub fn test_signature_deserialization() -> Result<(), Box<dyn std::error::Error>> {
        let signature = r##"
<ds:Signature xmlns:ds="http://www.w3.org/2000/09/xmldsig#">
  <ds:SignedInfo><ds:CanonicalizationMethod Algorithm="http://www.w3.org/2001/10/xml-exc-c14n#"/>
    <ds:SignatureMethod Algorithm="http://www.w3.org/2001/04/xmldsig-more#rsa-sha256"/>
  <ds:Reference URI="#pfxe33e94d1-ae1f-a607-5c5d-f0fd9d1bd963"><ds:Transforms><ds:Transform Algorithm="http://www.w3.org/2000/09/xmldsig#enveloped-signature"/><ds:Transform Algorithm="http://www.w3.org/2001/10/xml-exc-c14n#"/></ds:Transforms><ds:DigestMethod Algorithm="http://www.w3.org/2000/09/xmldsig#sha1"/><ds:DigestValue/></ds:Reference></ds:SignedInfo><ds:SignatureValue/>
</ds:Signature>
"##;
        let deserialized: Signature = quick_xml::de::from_str(signature)?;
        let serialized = deserialized.to_string()?;
        let re_deserialized: Signature = quick_xml::de::from_str(&serialized)?;
        assert_eq!(deserialized, re_deserialized);

        Ok(())
    }

    #[test]
    pub fn test_signedinfo_deserialization() -> Result<(), Box<dyn std::error::Error>> {
        let signed_info = r##"
<ds:SignedInfo><ds:CanonicalizationMethod Algorithm="http://www.w3.org/2001/10/xml-exc-c14n#"/>
  <ds:SignatureMethod Algorithm="http://www.w3.org/2001/04/xmldsig-more#rsa-sha256"/>
<ds:Reference URI="#pfxe33e94d1-ae1f-a607-5c5d-f0fd9d1bd963"><ds:Transforms><ds:Transform Algorithm="http://www.w3.org/2000/09/xmldsig#enveloped-signature"/><ds:Transform Algorithm="http://www.w3.org/2001/10/xml-exc-c14n#"/></ds:Transforms><ds:DigestMethod Algorithm="http://www.w3.org/2000/09/xmldsig#sha1"/><ds:DigestValue/></ds:Reference></ds:SignedInfo>
"##;
        let deserialized: SignedInfo = quick_xml::de::from_str(signed_info)?;
        let serialized = deserialized.to_string()?;
        let re_deserialized: SignedInfo = quick_xml::de::from_str(&serialized)?;
        assert_eq!(deserialized, re_deserialized);

        Ok(())
    }

    #[test]
    pub fn test_canonicalizationmethod_deserialization() -> Result<(), Box<dyn std::error::Error>> {
        let canonicalization_method =
            r#"<ds:CanonicalizationMethod Algorithm="http://www.w3.org/2001/10/xml-exc-c14n#"/>"#;
        let deserialized: CanonicalizationMethod =
            quick_xml::de::from_str(canonicalization_method)?;
        let serialized = deserialized.to_string()?;
        let re_deserialized: CanonicalizationMethod = quick_xml::de::from_str(&serialized)?;
        assert_eq!(deserialized, re_deserialized);

        Ok(())
    }

    #[test]
    pub fn test_signaturemethod_deserialization() -> Result<(), Box<dyn std::error::Error>> {
        let signature_method = r#"<ds:SignatureMethod Algorithm="http://www.w3.org/2001/04/xmldsig-more#rsa-sha256"/>"#;
        let deserialized: SignatureMethod = quick_xml::de::from_str(signature_method)?;
        let serialized = deserialized.to_string()?;
        let re_deserialized: SignatureMethod = quick_xml::de::from_str(&serialized)?;
        assert_eq!(deserialized, re_deserialized);

        let algo = r#"<ds:SignatureMethod Algorithm="UNSUPPORTED" />"#;
        let deserialized: SignatureMethod = quick_xml::de::from_str(algo)?;
        let serialized = deserialized.to_string()?;
        let re_deserialized: SignatureMethod = quick_xml::de::from_str(&serialized)?;
        assert_eq!(deserialized, re_deserialized);

        Ok(())
    }

    #[test]
    pub fn test_transform_deserialization() -> Result<(), Box<dyn std::error::Error>> {
        let transforms = r#"<ds:Transforms><ds:Transform Algorithm="http://www.w3.org/2000/09/xmldsig#enveloped-signature"/><ds:Transform Algorithm="http://www.w3.org/2001/10/xml-exc-c14n#"/></ds:Transforms>"#;
        let deserialized: Transforms = quick_xml::de::from_str(transforms)?;
        let serialized = deserialized.to_string()?;
        let re_deserialized: Transforms = quick_xml::de::from_str(&serialized)?;
        assert_eq!(deserialized, re_deserialized);

        Ok(())
    }

    #[test]
    pub fn test_digestmethod_deserialization() -> Result<(), Box<dyn std::error::Error>> {
        let digest_method =
            r#"<ds:DigestMethod Algorithm="http://www.w3.org/2000/09/xmldsig#sha1" />"#;
        let deserialized: DigestMethod = quick_xml::de::from_str(digest_method)?;
        let serialized = deserialized.to_string()?;
        let re_deserialized: DigestMethod = quick_xml::de::from_str(&serialized)?;
        assert_eq!(deserialized, re_deserialized);

        let digest_method = r#"<ds:DigestMethod Algorithm="UNSUPPORTED" />"#;
        let deserialized: DigestMethod = quick_xml::de::from_str(digest_method)?;
        let serialized = deserialized.to_string()?;
        let re_deserialized: DigestMethod = quick_xml::de::from_str(&serialized)?;
        assert_eq!(deserialized, re_deserialized);

        Ok(())
    }
}
