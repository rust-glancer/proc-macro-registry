#[cfg(feature = "v1")]
mod v1 {
    #[duckdb::duckdb_entrypoint_c_api(ext_name = "test_extension", min_duckdb_version = "v1.2.0")]
    fn register(_connection: duckdb::Connection) -> duckdb::Result<()> {
        Ok(())
    }

    const _: unsafe extern "C" fn(
        duckdb::ffi::duckdb_extension_info,
        *const duckdb::ffi::duckdb_extension_access,
    ) -> bool = test_extension_init_c_api;
}

#[cfg(feature = "neo")]
mod neo {
    use duckdb_loadable_macros::{
        AsDuckDBType, AsFromValue, AsNativeElement, AsToValue, DropHandle,
    };
    use duckdb_neo::{
        AsDuckDB, AsDuckDBUnion, AsRaw, DuckDBType, FromRaw, FromValue, ToValue,
        duckdb_entrypoint_c_api_v2,
        extension::Extension,
        ffi,
        vector::{NativeElement, RowReader, RowWriter, WithReader, WithWriter},
    };

    #[duckdb_entrypoint_c_api_v2(extension_name = "test_neo", api_version = "v2.0.1")]
    fn register(_extension: &Extension) -> duckdb_neo::Result<()> {
        Ok(())
    }

    const _: unsafe extern "C" fn(*mut ffi::duckdb_v2_extension_input) = test_neo_init_c_api_v2;
    const _: unsafe extern "C" fn(*mut ffi::duckdb_extension_descriptor) -> i32 =
        duckdb_extension_test_neo_describe;

    #[derive(AsRaw, FromRaw)]
    struct Handle {
        handle: usize,
        #[raw]
        raw: u32,
    }

    #[derive(AsRaw, FromRaw)]
    struct TupleHandle(u8, #[raw] u32);

    fn destroy(handle: &mut u32) -> ffi::DUCKDB_V2_ERROR {
        *handle = 0;
        ffi::DUCKDB_V2_ERROR::DUCKDB_V2_ERROR_NONE
    }

    #[derive(DropHandle)]
    #[drop_handle(destroy)]
    struct OwnedHandle(u8, #[raw] u32);

    #[derive(AsDuckDB)]
    #[duckdb(reader, writer)]
    pub struct Record {
        #[duckdb(rename = "sql_n")]
        pub n: Option<i32>,
    }

    #[derive(AsDuckDBType, AsToValue, AsFromValue, AsNativeElement)]
    struct OtherRecord {
        n: i32,
    }

    #[derive(AsDuckDBUnion)]
    enum Choice {
        #[duckdb(rename = "sql_n")]
        Number(i32),
        Text(String),
    }

    fn value_traits<T: DuckDBType + ToValue + FromValue + NativeElement>() {}
    fn row_traits<T: WithReader + WithWriter>() {}
    fn reader<T: RowReader>() {}
    fn writer<T: RowWriter>() {}

    #[test]
    fn record_and_raw_handle_traits() {
        value_traits::<Record>();
        value_traits::<OtherRecord>();
        value_traits::<Choice>();
        row_traits::<Record>();
        reader::<RecordReader<'_>>();
        writer::<RecordWriter<'_>>();

        // This fixture stores ordinary integers, not handles to a live database.
        let handle = unsafe { Handle::from_raw(7) };
        assert_eq!(unsafe { handle.get_raw() }, 7);
        assert_eq!(handle.handle, 0);
        let tuple = unsafe { TupleHandle::from_raw(8) };
        assert_eq!(unsafe { tuple.get_raw() }, 8);
        assert_eq!(tuple.0, 0);
        drop(OwnedHandle(0, 1));
    }
}
