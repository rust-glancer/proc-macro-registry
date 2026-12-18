use time::format_description::{FormatDescriptionV3, StaticFormatDescription};
use time::macros::{date, datetime, format_description, offset, time, timestamp, utc_datetime};
use time::{Date, OffsetDateTime, PrimitiveDateTime, Time, Timestamp, UtcDateTime, UtcOffset};

pub const ORDINAL: Date = date!(2024 - 060);
pub const WEEK: Date = date!(2024 - W09 - 4);
pub const CLOCK: Time = time!(1 pm);
pub const OFFSET: UtcOffset = offset!(-01:30);
pub const PLAIN: PrimitiveDateTime = datetime!(2024-02-29 12:00);
pub const DATETIME_UTC: OffsetDateTime = datetime!(2024-02-29 12:00 UTC);
pub const DATETIME_OFFSET: OffsetDateTime = datetime!(2024-02-29 12:00 -01:30);
pub const UTC: UtcDateTime = utc_datetime!(2024-02-29 12:00);
pub const ORDINAL_OFFSET: OffsetDateTime = datetime!(2024-060 12:00 +01:30);
pub const WEEK_PLAIN: PrimitiveDateTime = datetime!(2024-W 09-4 12:00);
pub const AFTERNOON: PrimitiveDateTime = datetime!(2024-02-29 1 PM);
pub const ORDINAL_UTC: UtcDateTime = utc_datetime!(2024-060 12:00);
pub const WEEK_TIMESTAMP: Timestamp = timestamp!(2024-W 09-4 12:00);
pub const FRACTIONAL: Timestamp = timestamp!(-0.25);
pub const TS: Timestamp = timestamp!(2024-02-29 12:00);
pub const FORMAT: StaticFormatDescription = format_description!("[year]-[month]-[day]");
pub const FORMAT_V3: FormatDescriptionV3<'static> = format_description!(version = 3, "[year]");

time::serde::format_description!(my_date, Date, FORMAT);
time::serde::format_description!(pub(crate) mod my_date_v3 [time::Date] = FORMAT_V3);

#[derive(serde::Serialize, serde::Deserialize)]
pub struct UsesCustomFormat {
    #[serde(with = "my_date")]
    pub day: Date,
    #[serde(with = "my_date_v3::option", default)]
    pub optional_day: Option<Date>,
}
