use time::format_description::BorrowedFormatItem;
use time::macros::{date, datetime, format_description, offset, time};
use time::{Date, OffsetDateTime, PrimitiveDateTime, Time, UtcOffset};

pub const ORDINAL: Date = date!(2024 - 060);
pub const WEEK: Date = date!(2024 - W09 - 4);
pub const CLOCK: Time = time!(1 pm);
pub const OFFSET: UtcOffset = offset!(-01:30);
pub const PLAIN: PrimitiveDateTime = datetime!(2024-02-29 12:00);
pub const DATETIME_UTC: OffsetDateTime = datetime!(2024-02-29 12:00 UTC);
pub const DATETIME_OFFSET: OffsetDateTime = datetime!(2024-02-29 12:00 -01:30);
pub const ORDINAL_OFFSET: OffsetDateTime = datetime!(2024-060 12:00 +01:30);
pub const WEEK_PLAIN: PrimitiveDateTime = datetime!(2024-W 09-4 12:00);
pub const AFTERNOON: PrimitiveDateTime = datetime!(2024-02-29 1 PM);
pub const FORMAT: &'static [BorrowedFormatItem<'static>] = format_description!("[year]-[month]-[day]");

time::serde::format_description!(my_date, Date, FORMAT);

#[derive(serde::Serialize, serde::Deserialize)]
pub struct UsesCustomFormat {
    #[serde(with = "my_date")]
    pub day: Date,
    #[serde(with = "my_date::option", default)]
    pub optional_day: Option<Date>,
}
