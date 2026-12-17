//! Section 24.7: Choosing between concurrency models.

/// Architectural concurrency model recommended for a workload.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConcurrencyModel {
    SingleThreaded,
    DataParallelPool,
    BoundedChannelPipeline,
    SharedStateAndAtomics,
    SingleThreadReactor,
    AsyncTokio,
    HybridAsyncWithBlockingActor,
}

/// High-level workload characteristics guiding the concurrency architecture choice.
#[derive(Debug, Clone, Copy, Default)]
pub struct WorkloadProfile {
    pub high_network_concurrency: bool,
    pub uses_blocking_storage_or_ffi: bool,
    pub streaming_multi_stage: bool,
    pub cpu_data_parallel: bool,
    pub shared_mutable_tree_or_index: bool,
    pub minimal_dependencies_required: bool,
}

/// Maps a workload profile to the simplest concurrency architecture that fits.
pub fn recommend_model(p: &WorkloadProfile) -> ConcurrencyModel {
    if p.high_network_concurrency && p.uses_blocking_storage_or_ffi {
        ConcurrencyModel::HybridAsyncWithBlockingActor
    } else if p.high_network_concurrency && p.minimal_dependencies_required {
        ConcurrencyModel::SingleThreadReactor
    } else if p.high_network_concurrency {
        ConcurrencyModel::AsyncTokio
    } else if p.streaming_multi_stage {
        ConcurrencyModel::BoundedChannelPipeline
    } else if p.cpu_data_parallel {
        ConcurrencyModel::DataParallelPool
    } else if p.shared_mutable_tree_or_index {
        ConcurrencyModel::SharedStateAndAtomics
    } else {
        ConcurrencyModel::SingleThreaded
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_book_projects_to_their_architectures() {
        // Project A (textkit): single-threaded synchronous CLI + TUI.
        assert_eq!(
            recommend_model(&WorkloadProfile::default()),
            ConcurrencyModel::SingleThreaded
        );
        // Project B (kvstore mio server): minimal-dep nonblocking reactor.
        assert_eq!(
            recommend_model(&WorkloadProfile {
                high_network_concurrency: true,
                minimal_dependencies_required: true,
                ..WorkloadProfile::default()
            }),
            ConcurrencyModel::SingleThreadReactor
        );
        // Project C (diskmap): parallel filesystem walk with shared map + atomics.
        assert_eq!(
            recommend_model(&WorkloadProfile {
                shared_mutable_tree_or_index: true,
                ..WorkloadProfile::default()
            }),
            ConcurrencyModel::SharedStateAndAtomics
        );
        // Project D (etl): streaming bounded-channel pipeline.
        assert_eq!(
            recommend_model(&WorkloadProfile {
                streaming_multi_stage: true,
                ..WorkloadProfile::default()
            }),
            ConcurrencyModel::BoundedChannelPipeline
        );
        // Project F (MCP server calling Projects B/C/D): hybrid async + blocking pool/actor.
        assert_eq!(
            recommend_model(&WorkloadProfile {
                high_network_concurrency: true,
                uses_blocking_storage_or_ffi: true,
                ..WorkloadProfile::default()
            }),
            ConcurrencyModel::HybridAsyncWithBlockingActor
        );
    }
}
