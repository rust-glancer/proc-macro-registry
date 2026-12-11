secure::secure_str_brotli!("report", "fixture text");
secure::include_secure_bytes_brotli!("fixture.txt", "fixture");
secure::secure_str_aes!("01234567890123456789012345678901", "sample", "fixture text");
