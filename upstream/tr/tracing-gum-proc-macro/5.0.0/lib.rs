pub fn log_candidate(hash: tracing_gum::CandidateHash, counter: &mut tracing_gum::Freq) {
    tracing_gum::info!(target: "worker", "ready");
    tracing_gum::warn!(candidate_hash = % hash, "retry");
    tracing_gum::warn_if_frequent!(
        freq: counter,
        max_rate: tracing_gum::Times::PerMinute(3),
        "retry"
    );
}
