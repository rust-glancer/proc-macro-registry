use concordium_base::common::{
    base16_ignore_length_decode, base16_ignore_length_encode, Deserial,
    SerdeBase16IgnoreLengthSerialize, SerdeBase16Serialize, Serial, Serialize,
};

#[derive(Serialize)]
struct Message {
    #[size_length = 2]
    bytes: Vec<u8>,
}

#[derive(Serial, Deserial)]
enum Payload {
    Value(u32),
    Absent,
}

#[derive(Serialize, SerdeBase16Serialize)]
struct HexValue(u32);

#[derive(Serialize, SerdeBase16IgnoreLengthSerialize)]
struct HexBytes(Vec<u8>);

const PAYMENT_TAG: u64 = 40000;

#[derive(CborSerialize, CborDeserialize)]
#[cbor(tag = PAYMENT_TAG)]
struct Payment {
    #[cbor(key = "quantity")]
    amount: u64,
}

#[derive(CborSerialize, CborDeserialize)]
#[cbor(map)]
enum Request {
    Payment(Payment),
}

#[derive(CborSerialize, CborDeserialize)]
#[cbor(transparent)]
struct Amount(u64);

#[derive(CborSerialize, CborDeserialize)]
#[cbor(tagged)]
enum TaggedRequest {
    #[cbor(tag = 40001)]
    Payment(Payment),
}
