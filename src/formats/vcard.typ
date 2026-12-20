// vCard (.vcf), readable by most address books.

#import "../utility.typ": encode as cbor-arg, plugin

/// Contacts.
/// - contacts: array of dictionaries with `name` (or `given`/`family`) and
///   optionally `prefix`, `additional`, `suffix`, `nickname`, `org`, `title`,
///   `role`, `email`, `phone`, `url` (each a value, an array, or
///   `(value: .., type: "work")`), `address` (`(street:, city:, region:,
///   postcode:, country:, type:)` or an array), `birthday` (datetime), `note`,
///   `categories`, `photo` (bytes) with `photo-type`, and `uid`.
/// - version: "4.0" or "3.0" (for older address books).
#let encode(contacts, version: "4.0") = plugin.vcard_encode(cbor-arg(contacts), cbor-arg((version: version)))
