use std::sync::LazyLock;
use std::time::Duration;

use prometheus::{
    register_counter_vec, register_gauge_vec, register_histogram_vec, register_int_counter_vec,
    register_int_gauge_vec, IntCounterVec, Opts,
};
use prometheus_static_metric::{
    auto_flush_from, make_auto_flush_static_metric, make_static_metric,
    register_static_counter_vec, register_static_gauge_vec, register_static_histogram_vec,
    register_static_int_counter_vec, register_static_int_gauge_vec,
};

make_static_metric! {
    pub label_enum Outcome {
        ok,
        failed: "error",
    }

    pub struct Counts: Counter {
        "kind" => { ok, failed: "error" },
    }

    pub struct IntegerCounts: IntCounter {
        "kind" => { ok, failed },
    }

    pub struct Gauges: Gauge {
        "kind" => { ok, failed },
    }

    pub struct IntegerGauges: IntGauge {
        "kind" => { ok, failed },
    }

    pub struct Timings: Histogram {
        "kind" => { ok, failed },
    }
}

make_auto_flush_static_metric! {
    pub struct LocalCounts: LocalIntCounter {
        "kind" => { ok, failed },
    }
}

static SOURCE: LazyLock<IntCounterVec> = LazyLock::new(|| {
    IntCounterVec::new(
        Opts::new("witness_auto_total", "Auto-flush counters"),
        &["kind"],
    )
    .expect("valid metric")
});

pub fn exercise() -> prometheus::Result<()> {
    let counts = register_static_counter_vec!(Counts, "witness_counts", "Counts", &["kind"])?;
    counts.ok.inc();
    counts
        .try_get(Outcome::failed.get_str())
        .expect("known label")
        .inc();

    let counts =
        register_static_int_counter_vec!(IntegerCounts, "witness_int_counts", "Counts", &["kind"])?;
    counts.ok.inc();

    let gauges = register_static_gauge_vec!(Gauges, "witness_gauges", "Gauges", &["kind"])?;
    gauges.ok.set(2.0);

    let gauges =
        register_static_int_gauge_vec!(IntegerGauges, "witness_int_gauges", "Gauges", &["kind"])?;
    gauges.ok.set(2);

    let timings = register_static_histogram_vec!(
        Timings,
        "witness_timings",
        "Timings",
        &["kind"],
        vec![1.0, 2.0]
    )?;
    timings.ok.observe(1.5);

    let local = auto_flush_from!(SOURCE, LocalCounts, Duration::from_secs(2));
    local.ok.inc();
    local.flush();

    Ok(())
}
