# xmip-core-contract

The Contract: what a Stream must be for Xmip to accept it as a Message. A
`Contract` identifies whether a Stream is its format and validates it,
answering with issues an operator can read. It holds well-formedness always,
and conformance when a Location names a reference: a schema, a message type,
a layout (ADR-0042). It does not parse for its own sake, serialize or
execute a Path: the representation technologies materialize, Paths address,
and a Contract evaluates (`repository-model.md` section 5).

## What every technology shares

What every format technology shares lives here rather than in each
(ADR-0044):

- the `Contract` and `ContractFactory` traits, and the issue and result
  constructors;
- `contract::text`, the Stream as text, decoded once and shared by
  `identify` and `validate`, and the whole bytes through `XmipStream::load`:
  content that could not be read is the contract's error (`ContractError`
  converts from `stream::Unread`), never empty content and never an issue,
  and content read that is not UTF-8 is the contract's to judge;
- `place::Place`, where an issue is, walked one step per level and spelled
  only when an issue is raised, in the representation's own form: a JSON
  (JavaScript Object Notation) document as a JSON Pointer (RFC 6901, the
  empty pointer for the whole document), a binary datum by field names
  (`order.lines[2]`), an XML (Extensible Markup Language) document as an
  XPath (`/order/line[2]/@currency`);
- `reference`, the `$ref` the OpenAPI, AsyncAPI and JSON Schema
  technologies read one way: a URI (Uniform Resource Identifier) fragment,
  percent-decoded by `xmip-core-library-codec` before it is a JSON Pointer;
- the layout types, and the segment of EDI (electronic data interchange)
  that UN/EDIFACT (the United Nations' EDI standard) and ASC X12 (the
  Accredited Standards Committee X12's) share;
- `export`, which makes a Rust contract a module a node loads through the C
  ABI (application binary interface).

What a Location gives a contract is declared by the contract itself:
`ContractFactory::settings`, in the shape a transport's settings take
(`xcore::settings`), read through by `open` (ADR-0064, amendment
2026-09-26).

## Where a contract is called today

The System Tests hold their generated content to the contract technologies
they link, and the runtime's Module loader opens a library's contract table
and configures, starts and stops it
([built, in the assembled service](../../../../doc/architecture/estate-map.md#module-loading)).
A node validates bounded Messages at a Receive Location and its Port, with the
technologies its site names
([built, in the assembled service](../../../../doc/architecture/estate-map.md#arrival-validation)).
A node refuses to start where a Contract names a technology it was not built
with, would decode without
validating, on a Location that takes large Messages, and on a Send Location.

## The technologies

Each format is a technology mounted under this repository, `csv` the
reference: asyncapi, avro, csv, edi-edifact, edi-x12, fhir, fixed-width,
graphql-schema, hl7-v2, json-schema, openapi, protobuf, regex, schematron,
sql, toml, toon, wsdl, xml-schema and yaml. `architecture.toml` names them,
ADR-0010 and ADR-0042 govern them, and
[Adding a contract](doc/adding-a-contract.md) says how one is added.
