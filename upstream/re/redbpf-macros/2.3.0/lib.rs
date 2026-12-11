#![no_std]

use redbpf_macros::{map, program};
use redbpf_probes::maps::PerfMap;

program!(0xFFFF_FFFE, "GPL");

#[map]
static mut SAMPLES: PerfMap<u64> = PerfMap::with_max_entries(4);

#[map(link_section = "maps/sample_counts")]
pub static mut COUNTS: PerfMap<u64> = PerfMap::with_max_entries(8);

const _: [u8; 4] = _license;
const _: u32 = _version;

mod entries {
    use redbpf_macros::{kprobe, kretprobe};
    use redbpf_probes::kprobe::prelude::{c_void, Registers};

    #[kprobe("selected_event")]
    fn visit(_ctx: Registers) {}

    #[kretprobe]
    fn finish(_ctx: Registers) {}
}

mod user_entries {
    use redbpf_macros::{uprobe, uretprobe};
    use redbpf_probes::uprobe::prelude::{c_void, Registers};

    #[uprobe]
    fn enter(_ctx: Registers) {}

    #[uretprobe]
    fn leave(_ctx: Registers) {}
}

mod packets {
    use redbpf_macros::xdp;
    use redbpf_probes::xdp::prelude::{XdpAction, XdpContext, XdpResult};

    #[xdp]
    fn accept_packet(_ctx: XdpContext) -> XdpResult {
        Ok(XdpAction::Pass)
    }
}

mod socket_packets {
    use redbpf_macros::socket_filter;
    use redbpf_probes::socket_filter::prelude::{SkBuff, SkBuffAction, SkBuffResult};

    #[socket_filter]
    fn ignore_packet(_ctx: SkBuff) -> SkBuffResult {
        Ok(SkBuffAction::Ignore)
    }
}

mod streams {
    use redbpf_macros::{stream_parser, stream_verdict};
    use redbpf_probes::sockmap::prelude::{
        SkAction, SkBuff, StreamParserAction, StreamParserResult,
    };

    #[stream_parser]
    fn await_message(_ctx: SkBuff) -> StreamParserResult {
        Ok(StreamParserAction::MoreDataWanted)
    }

    #[stream_verdict]
    fn accept_message(_ctx: SkBuff) -> SkAction {
        SkAction::Pass
    }
}

mod traffic {
    use redbpf_macros::tc_action;
    use redbpf_probes::tc::prelude::{SkBuff, TcAction, TcActionResult};

    #[tc_action]
    fn accept_traffic(_ctx: SkBuff) -> TcActionResult {
        Ok(TcAction::Ok)
    }
}

mod tasks {
    use redbpf_macros::task_iter;
    use redbpf_probes::bpf_iter::prelude::{bpf_iter__task, BPFIterAction, TaskIterContext};

    #[task_iter]
    fn visit_task(_ctx: TaskIterContext) -> BPFIterAction {
        BPFIterAction::Ok
    }
}
