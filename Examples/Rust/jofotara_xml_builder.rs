//! JoFotara UBL 2.1 XML builder example for Jordan.
//!
//! Educational, standalone starter extracted conceptually from the public
//! BarakaPOS implementation. It is intentionally decoupled from BarakaPOS:
//! no database access, application models, merchant data, or credentials.
//!
//! IMPORTANT:
//! - Confirm the current ISTD technical specification and your registration.
//! - The example is not an official ISTD SDK and is not certified for production.
//! - All monetary values are represented as integer JOD fils (1 JOD = 1,000 fils).
//! - Replace the sample values in `example_invoice()` before using this code.

use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DocumentType {
    StandardInvoice,
    SimplifiedInvoice,
    CreditNote,
}

impl DocumentType {
    pub fn type_code(self) -> &'static str {
        match self {
            Self::StandardInvoice | Self::SimplifiedInvoice => "388",
            Self::CreditNote => "381",
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub enum TransactionScope {
    Local,
    Export,
    DevelopmentZone,
}

impl TransactionScope {
    fn digit(self) -> char {
        match self {
            Self::Local => '0',
            Self::Export => '1',
            Self::DevelopmentZone => '2',
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub enum PaymentClassification {
    Cash,
    Receivable,
}

impl PaymentClassification {
    fn digit(self) -> char {
        match self {
            Self::Cash => '1',
            Self::Receivable => '2',
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub enum TaxFamily {
    IncomeTax,
    GeneralSalesTax,
    SpecialSalesTax,
}

impl TaxFamily {
    fn digit(self) -> char {
        match self {
            Self::IncomeTax => '1',
            Self::GeneralSalesTax => '2',
            Self::SpecialSalesTax => '3',
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct InvoiceClassification {
    pub transaction_scope: TransactionScope,
    pub payment_classification: PaymentClassification,
    pub tax_family: TaxFamily,
}

impl InvoiceClassification {
    /// The JoFotara subtype used in the InvoiceTypeCode `name` attribute.
    pub fn subtype_code(self) -> String {
        format!(
            "{}{}{}",
            self.transaction_scope.digit(),
            self.payment_classification.digit(),
            self.tax_family.digit()
        )
    }
}

#[derive(Debug, Clone)]
pub struct Party {
    pub name: String,
    pub tax_number: Option<String>,
    pub street: String,
    pub city: String,
    /// ISO 3166-1 alpha-2 country code, e.g. "JO".
    pub country_code: String,
    pub phone: Option<String>,
}

#[derive(Debug, Clone)]
pub struct InvoiceLine {
    pub line_number: usize,
    pub description: String,
    pub quantity: String,
    /// UBL unit code, e.g. "PCE". Confirm the appropriate code for your unit.
    pub unit_code: String,
    /// JOD fils: 1 JOD = 1,000 fils.
    pub unit_price_fils: i64,
    pub line_net_fils: i64,
    pub tax_fils: i64,
    pub line_gross_fils: i64,
    pub tax_percent: String,
    /// JoFotara tax category used by this example: S, Z, or O.
    pub tax_category: String,
    pub exemption_reason_code: Option<String>,
    pub exemption_reason: Option<String>,
}

#[derive(Debug, Clone)]
pub struct CreditNoteReference {
    pub original_invoice_number: String,
    pub original_invoice_uuid: String,
    /// Original invoice total in JOD fils.
    pub original_invoice_total_fils: i64,
    pub reason: String,
}

#[derive(Debug, Clone)]
pub struct Invoice {
    pub document_type: DocumentType,
    pub classification: InvoiceClassification,
    pub invoice_number: String,
    pub uuid: String,
    pub issue_date: String, // YYYY-MM-DD
    pub issue_time: String, // HH:MM:SS
    pub icv: u64,
    pub currency: String,
    pub supplier: Party,
    pub customer: Party,
    pub activity_serial_number: String,
    /// Payment means code must match the actual payment method and current ISTD rules.
    pub payment_means_code: String,
    pub lines: Vec<InvoiceLine>,
    pub total_discount_fils: i64,
    pub credit_note_reference: Option<CreditNoteReference>,
}

fn escape_xml(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

/// Format integer fils as a JOD decimal with exactly three fractional digits.
fn jod(fils: i64) -> String {
    let sign = if fils < 0 { "-" } else { "" };
    let absolute = fils.unsigned_abs();
    format!("{sign}{}.{:03}", absolute / 1000, absolute % 1000)
}

fn optional_tax_number(party: &Party) -> String {
    match party.tax_number.as_deref() {
        Some(number) if !number.trim().is_empty() => format!(
            r#"<cac:PartyIdentification><cbc:ID schemeID="TN">{}</cbc:ID></cac:PartyIdentification>"#,
            escape_xml(number.trim())
        ),
        _ => String::new(),
    }
}

fn party_xml(wrapper: &str, party: &Party) -> String {
    let tax_number = party.tax_number.as_deref().unwrap_or_default();
    let phone_xml = party.phone.as_deref().filter(|s| !s.trim().is_empty())
        .map(|s| format!("<cac:Contact><cbc:Telephone>{}</cbc:Telephone></cac:Contact>", escape_xml(s)))
        .unwrap_or_default();

    format!(
        r#"
  <cac:{wrapper}>
    <cac:Party>
      {identification}
      <cac:PartyName><cbc:Name>{name}</cbc:Name></cac:PartyName>
      <cac:PostalAddress>
        <cbc:StreetName>{street}</cbc:StreetName>
        <cbc:CityName>{city}</cbc:CityName>
        <cac:Country><cbc:IdentificationCode>{country}</cbc:IdentificationCode></cac:Country>
      </cac:PostalAddress>
      <cac:PartyTaxScheme>
        <cbc:CompanyID>{tax_number}</cbc:CompanyID>
        <cac:TaxScheme><cbc:ID>VAT</cbc:ID></cac:TaxScheme>
      </cac:PartyTaxScheme>
      <cac:PartyLegalEntity><cbc:RegistrationName>{name}</cbc:RegistrationName></cac:PartyLegalEntity>
      {phone}
    </cac:Party>
  </cac:{wrapper}>"#,
        wrapper = wrapper,
        identification = optional_tax_number(party),
        name = escape_xml(&party.name),
        street = escape_xml(&party.street),
        city = escape_xml(&party.city),
        country = escape_xml(&party.country_code),
        tax_number = escape_xml(tax_number),
        phone = phone_xml,
    )
}

fn validate_invoice(invoice: &Invoice) -> Result<(), String> {
    if invoice.invoice_number.trim().is_empty() {
        return Err("Invoice number is required".into());
    }
    if Uuid::parse_str(&invoice.uuid).is_err() {
        return Err("A valid UUID is required".into());
    }
    if invoice.icv == 0 {
        return Err("ICV must be a positive monotonically increasing counter".into());
    }
    if invoice.activity_serial_number.len() < 4
        || invoice.activity_serial_number.len() > 15
        || !invoice.activity_serial_number.bytes().all(|b| b.is_ascii_digit())
    {
        return Err("Activity serial number must contain 4-15 ASCII digits".into());
    }
    if invoice.lines.is_empty() {
        return Err("At least one invoice line is required".into());
    }
    if invoice.document_type == DocumentType::CreditNote
        && invoice.credit_note_reference.is_none()
    {
        return Err("Credit note requires an original invoice reference".into());
    }
    for line in &invoice.lines {
        if !matches!(line.tax_category.as_str(), "S" | "Z" | "O") {
            return Err(format!("Unsupported tax category: {}", line.tax_category));
        }
        if line.quantity.trim().is_empty() || line.description.trim().is_empty() {
            return Err("Each line requires a description and quantity".into());
        }
    }
    Ok(())
}

fn line_xml(line: &InvoiceLine, currency: &str) -> String {
    let exemption = match (&line.exemption_reason_code, &line.exemption_reason) {
        (Some(code), Some(reason)) if !code.is_empty() || !reason.is_empty() => format!(
            "<cbc:TaxExemptionReasonCode>{}</cbc:TaxExemptionReasonCode>\
             <cbc:TaxExemptionReason>{}</cbc:TaxExemptionReason>",
            escape_xml(code),
            escape_xml(reason)
        ),
        _ => String::new(),
    };

    format!(
        r#"
  <cac:InvoiceLine>
    <cbc:ID>{line_number}</cbc:ID>
    <cbc:InvoicedQuantity unitCode="{unit_code}">{quantity}</cbc:InvoicedQuantity>
    <cbc:LineExtensionAmount currencyID="{currency}">{line_net}</cbc:LineExtensionAmount>
    <cac:TaxTotal>
      <cbc:TaxAmount currencyID="{currency}">{tax}</cbc:TaxAmount>
      <cbc:RoundingAmount currencyID="{currency}">{gross}</cbc:RoundingAmount>
      <cac:TaxSubtotal>
        <cbc:TaxableAmount currencyID="{currency}">{line_net}</cbc:TaxableAmount>
        <cbc:TaxAmount currencyID="{currency}">{tax}</cbc:TaxAmount>
        <cac:TaxCategory>
          <cbc:ID>{category}</cbc:ID>
          <cbc:Percent>{tax_percent}</cbc:Percent>
          {exemption}
          <cac:TaxScheme><cbc:ID>VAT</cbc:ID></cac:TaxScheme>
        </cac:TaxCategory>
      </cac:TaxSubtotal>
    </cac:TaxTotal>
    <cac:Item>
      <cbc:Name>{description}</cbc:Name>
      <cac:ClassifiedTaxCategory>
        <cbc:ID>{category}</cbc:ID>
        <cbc:Percent>{tax_percent}</cbc:Percent>
        <cac:TaxScheme><cbc:ID>VAT</cbc:ID></cac:TaxScheme>
      </cac:ClassifiedTaxCategory>
    </cac:Item>
    <cac:Price>
      <cbc:PriceAmount currencyID="{currency}">{unit_price}</cbc:PriceAmount>
    </cac:Price>
  </cac:InvoiceLine>"#,
        line_number = line.line_number,
        unit_code = escape_xml(&line.unit_code),
        quantity = escape_xml(&line.quantity),
        currency = escape_xml(currency),
        line_net = jod(line.line_net_fils),
        tax = jod(line.tax_fils),
        gross = jod(line.line_gross_fils),
        category = escape_xml(&line.tax_category),
        tax_percent = escape_xml(&line.tax_percent),
        exemption = exemption,
        description = escape_xml(&line.description),
        unit_price = jod(line.unit_price_fils),
    )
}

/// Build UBL 2.1 XML using the same major document sections as the BarakaPOS builder.
/// The output must still be validated against the current ISTD rules before submission.
pub fn build_ubl_xml(invoice: &Invoice) -> Result<String, String> {
    validate_invoice(invoice)?;

    let currency = escape_xml(&invoice.currency);
    let subtype = invoice.classification.subtype_code();
    let mut xml = String::with_capacity(4096);

    xml.push_str(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<Invoice xmlns="urn:oasis:names:specification:ubl:schema:xsd:Invoice-2"
         xmlns:cac="urn:oasis:names:specification:ubl:schema:xsd:CommonAggregateComponents-2"
         xmlns:cbc="urn:oasis:names:specification:ubl:schema:xsd:CommonBasicComponents-2">
"#,
    );

    xml.push_str(&format!(
        "  <cbc:ProfileID>reporting:1.0</cbc:ProfileID>\n\
         <cbc:ID>{}</cbc:ID>\n\
         <cbc:UUID>{}</cbc:UUID>\n\
         <cbc:IssueDate>{}</cbc:IssueDate>\n\
         <cbc:IssueTime>{}</cbc:IssueTime>\n\
         <cbc:InvoiceTypeCode name=\"{}\">{}</cbc:InvoiceTypeCode>\n\
         <cbc:DocumentCurrencyCode>{}</cbc:DocumentCurrencyCode>\n\
         <cbc:TaxCurrencyCode>{}</cbc:TaxCurrencyCode>\n",
        escape_xml(&invoice.invoice_number),
        escape_xml(&invoice.uuid),
        escape_xml(&invoice.issue_date),
        escape_xml(&invoice.issue_time),
        subtype,
        invoice.document_type.type_code(),
        currency,
        currency,
    ));

    if let Some(reference) = &invoice.credit_note_reference {
        xml.push_str(&format!(
            r#"  <cac:BillingReference>
    <cac:InvoiceDocumentReference>
      <cbc:ID>{}</cbc:ID>
      <cbc:UUID>{}</cbc:UUID>
      <cbc:DocumentDescription>{}</cbc:DocumentDescription>
    </cac:InvoiceDocumentReference>
  </cac:BillingReference>
"#,
            escape_xml(&reference.original_invoice_number),
            escape_xml(&reference.original_invoice_uuid),
            jod(reference.original_invoice_total_fils),
        ));
    }

    xml.push_str(&format!(
        r#"  <cac:AdditionalDocumentReference>
    <cbc:ID>ICV</cbc:ID>
    <cbc:UUID>{}</cbc:UUID>
  </cac:AdditionalDocumentReference>
"#,
        invoice.icv
    ));

    xml.push_str(&party_xml("AccountingSupplierParty", &invoice.supplier));
    xml.push('\n');
    xml.push_str(&party_xml("AccountingCustomerParty", &invoice.customer));
    xml.push_str(&format!(
        r#"
  <cac:SellerSupplierParty>
    <cac:Party>
      <cac:PartyIdentification><cbc:ID>{}</cbc:ID></cac:PartyIdentification>
    </cac:Party>
  </cac:SellerSupplierParty>
  <cac:PaymentMeans>
    <cbc:PaymentMeansCode>{}</cbc:PaymentMeansCode>
"#,
        escape_xml(&invoice.activity_serial_number),
        escape_xml(&invoice.payment_means_code),
    ));

    if let Some(reference) = &invoice.credit_note_reference {
        xml.push_str(&format!(
            "    <cbc:InstructionNote>{}</cbc:InstructionNote>\n",
            escape_xml(&reference.reason)
        ));
    }
    xml.push_str("  </cac:PaymentMeans>\n");

    let line_net_total: i64 = invoice.lines.iter().map(|l| l.line_net_fils).sum();
    let tax_total: i64 = invoice.lines.iter().map(|l| l.tax_fils).sum();
    let payable = line_net_total + tax_total - invoice.total_discount_fils;

    xml.push_str(&format!(
        r#"  <cac:TaxTotal>
    <cbc:TaxAmount currencyID="{currency}">{tax_total}</cbc:TaxAmount>
  </cac:TaxTotal>
  <cac:LegalMonetaryTotal>
    <cbc:LineExtensionAmount currencyID="{currency}">{line_net}</cbc:LineExtensionAmount>
    <cbc:TaxExclusiveAmount currencyID="{currency}">{tax_exclusive}</cbc:TaxExclusiveAmount>
    <cbc:TaxInclusiveAmount currencyID="{currency}">{tax_inclusive}</cbc:TaxInclusiveAmount>
    <cbc:AllowanceTotalAmount currencyID="{currency}">{discount}</cbc:AllowanceTotalAmount>
    <cbc:PayableAmount currencyID="{currency}">{payable}</cbc:PayableAmount>
  </cac:LegalMonetaryTotal>
"#,
        currency = currency,
        tax_total = jod(tax_total),
        line_net = jod(line_net_total),
        tax_exclusive = jod(line_net_total),
        tax_inclusive = jod(line_net_total + tax_total),
        discount = jod(invoice.total_discount_fils),
        payable = jod(payable),
    ));

    for line in &invoice.lines {
        xml.push_str(&line_xml(line, &invoice.currency));
        xml.push('\n');
    }

    xml.push_str("</Invoice>\n");
    Ok(xml)
}

/// A clearly fake sample. Replace all values with your own validated data.
pub fn example_invoice() -> Invoice {
    Invoice {
        document_type: DocumentType::SimplifiedInvoice,
        classification: InvoiceClassification {
            transaction_scope: TransactionScope::Local,
            payment_classification: PaymentClassification::Cash,
            tax_family: TaxFamily::GeneralSalesTax,
        },
        invoice_number: "YOUR_UNIQUE_INVOICE_NUMBER".into(),
        uuid: Uuid::new_v4().to_string(),
        issue_date: "YYYY-MM-DD".into(),
        issue_time: "HH:MM:SS".into(),
        icv: 1, // Replace with your persisted, monotonically increasing counter.
        currency: "JOD".into(),
        supplier: Party {
            name: "YOUR_REGISTERED_BUSINESS_NAME".into(),
            tax_number: Some("YOUR_TAXPAYER_NUMBER".into()),
            street: "YOUR_REGISTERED_STREET_ADDRESS".into(),
            city: "YOUR_REGISTERED_CITY".into(),
            country_code: "JO".into(),
            phone: Some("YOUR_BUSINESS_PHONE".into()),
        },
        customer: Party {
            name: "YOUR_CUSTOMER_NAME".into(),
            tax_number: None,
            street: "YOUR_CUSTOMER_STREET".into(),
            city: "YOUR_CUSTOMER_CITY".into(),
            country_code: "JO".into(),
            phone: None,
        },
        activity_serial_number: "YOUR_ISTD_ACTIVITY_SERIAL_NUMBER".into(),
        payment_means_code: "YOUR_PAYMENT_MEANS_CODE".into(),
        lines: vec![InvoiceLine {
            line_number: 1,
            description: "YOUR_ITEM_DESCRIPTION".into(),
            quantity: "1.000".into(),
            unit_code: "PCE".into(),
            unit_price_fils: 1000,
            line_net_fils: 1000,
            tax_fils: 160,
            line_gross_fils: 1160,
            tax_percent: "16".into(),
            tax_category: "S".into(),
            exemption_reason_code: None,
            exemption_reason: None,
        }],
        total_discount_fils: 0,
        credit_note_reference: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jod_format_uses_three_decimal_places() {
        assert_eq!(jod(12345), "12.345");
        assert_eq!(jod(-5), "-0.005");
    }

    #[test]
    fn xml_escaping_handles_reserved_characters() {
        assert_eq!(escape_xml(r#"A&B < "C" 'D'"#), "A&amp;B &lt; &quot;C&quot; &apos;D&apos;");
    }

    #[test]
    fn subtype_is_three_digits() {
        let classification = InvoiceClassification {
            transaction_scope: TransactionScope::Local,
            payment_classification: PaymentClassification::Cash,
            tax_family: TaxFamily::GeneralSalesTax,
        };
        assert_eq!(classification.subtype_code(), "012");
    }
}
