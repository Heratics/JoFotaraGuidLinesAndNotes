# JoFotara Developer Guide — Jordan

Open, community-oriented starter resources for developers integrating Jordan's JoFotara e-invoicing service into their own applications.

This repository provides illustrative UBL XML templates, Rust examples, and practical integration notes. It is intended to reduce the amount of trial-and-error involved in building an integration.

> **Important:** This is an independent community resource, not an official ISTD/JoFotara SDK, specification, certification, or guarantee of acceptance. JoFotara requirements and validation rules can change. Always check the latest official instructions and test with the appropriate ISTD environment before using this in production.

## Repository contents

```text
JoFotaraGuidLines/
├── README.md
├── xml-templates/
│   ├── standard-invoice-388.xml
│   ├── simplified-invoice-388.xml
│   └── credit-note-381.xml
├── examples/
│   └── rust/
│       ├── jofotara_xml_builder.rs
│       └── jofotara_api_example.rs
└── documentation/
    └── JOFOTARA-INTEGRATION-NOTES.txt
```

### XML templates

- `xml-templates/standard-invoice-388.xml` — illustrative standard tax invoice structure.
- `xml-templates/simplified-invoice-388.xml` — illustrative simplified tax invoice structure.
- `xml-templates/credit-note-381.xml` — illustrative credit-note structure, including an original-invoice reference.

All `YOUR_*` values and date/time markers are placeholders. They must be replaced with valid values for the actual taxpayer, transaction, and document type.

### Rust examples

- `examples/rust/jofotara_xml_builder.rs` — standalone example data structures, validation, JOD formatting, XML escaping, and UBL XML construction.
- `examples/rust/jofotara_api_example.rs` — standalone example of Base64 encoding, HTTP submission, credential loading from environment variables, and response classification.

The examples are starting points, not a complete production integration. Review the limitations and verification checklist in `documentation/JOFOTARA-INTEGRATION-NOTES.txt`.

## Quick start

1. Read the integration notes before copying code.
2. Confirm the current JoFotara requirements for your taxpayer registration and document types.
3. Replace every placeholder with values from your own system.
4. Add the Rust dependencies listed in the header comments of `jofotara_api_example.rs`. The XML builder also uses the `uuid` crate.
5. Keep credentials outside source control. The API example reads `JOFOTARA_CLIENT_ID` and `JOFOTARA_SECRET_KEY` from environment variables.
6. Test XML generation, validation, submission, rejection handling, and retry behavior before production use.

## Important implementation principles

- Do not hardcode merchant credentials, taxpayer numbers, or activity serial numbers in a public repository.
- Do not assume an HTTP 200 response means the invoice was accepted.
- Do not create a new invoice identity when retrying the same unaccepted document unless the official rules require it.
- Persist your ICV counter safely and ensure it follows the applicable sequencing requirements.
- Use decimal-safe arithmetic. The Rust builder example represents JOD values as integer fils, where 1 JOD = 1,000 fils.
- Escape all dynamic XML text and attribute values. For production software, prefer a well-maintained XML library over manual string construction.
- Never fabricate a QR value. Store and use the value returned by JoFotara.
- Do not submit real taxpayer or customer information in public issue reports.

## Source and attribution

The examples were prepared as sanitized, standalone educational examples based on implementation lessons from the public BarakaPOS project. They are not a byte-for-byte copy of BarakaPOS's internal implementation and are not maintained or endorsed by the Jordanian Income and Sales Tax Department.

Original implementation reference:
https://github.com/Heratics/BarakaPOS/blob/main/src-tauri/src/jofotara_service.rs

## Contributions

Corrections, additional language examples, clearer documentation, and verified interoperability improvements are welcome. Please include the JoFotara rule or test evidence supporting any change to document structure or validation behavior.

Before submitting a contribution, ensure it contains no real credentials, taxpayer identifiers, customer information, private keys, database files, or production invoice XML.
