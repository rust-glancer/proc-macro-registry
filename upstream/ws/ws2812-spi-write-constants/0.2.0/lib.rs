use ws2812_spi_write_constants::ws2812_constants;

ws2812_constants!(SPI_PATTERNS);

pub const EXAMPLE: [u8; 4] = SPI_PATTERNS[0b0100_1100];
