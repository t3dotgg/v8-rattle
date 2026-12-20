// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/logging.h

use crate::include::v8_callbacks::LogEventStatus;
use crate::include::v8_embedder_state_scope::EmbedderStateTag;
use crate::include::v8_isolate::IsolateGroup;
use crate::include::v8_metrics::RecorderContextId;
use crate::include::v8_primitive::{ExternalOneByteStringResource, ExternalStringResourceBase};
use crate::include::v8_profiler::{
    CpuProfileNode, CpuProfileNodeSourceType, CpuProfileSource, CpuProfilingStatus, HeapGraphEdgeType,
    HeapGraphNodeType, HeapSnapshot,
};
use crate::include::v8_promise::{PromiseRejectEvent, PromiseState};
use crate::lib::compare::{CmpUnspecifiedParam, lt_strong_ordering_2};
use crate::lib::optional::optional;
use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::{basic_string_view, eq};
use crate::lib::vector::VectorStringAllocator;
use crate::opaque::GCEpochTag;
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::copies::lib::vector;
use crate::src::ic::stub_cache::StubCacheTable;
use crate::src::objects::map::Map;
use crate::src::objects::module::ModuleStatus;
use crate::src::objects::tagged::{Tagged, TaggedJSReceiver, TaggedObject, TaggedUnion};
use crate::src::objects::union::UnionMapTheHole;
use crate::src::profiler::profile_generator::CpuProfile;
use crate::test_::cctest::cctest::InitializationState;
use crate::test_::cctest::test_api::{ContextId, TestOneByteResource, TestResource};
use crate::test_::cctest::test_disasm_regex_helper::RegexParserStatus;
use crate::test_::shared::copies::src::base::strong_alias::cmp;

#[inline(always)]
pub unsafe fn cmp_eq_impl_test_one_byte_resource(
    lhs: *mut TestOneByteResource,
    rhs: *mut ExternalStringResourceBase,
) -> bool {
    &raw mut (*lhs).base.base == rhs
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_test_resource(lhs: *mut TestResource, rhs: *mut ExternalStringResourceBase) -> bool {
    &raw mut (*lhs).base.base == rhs
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_string_view(
    lhs: basic_string_view<i8, CharTraitsI8>,
    rhs: basic_string_view<i8, CharTraitsI8>,
) -> bool {
    eq(lhs, rhs)
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_string(lhs: *const VectorStringAllocator, rhs: *const VectorStringAllocator) -> bool {
    vector::eq(lhs, rhs)
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_cpu_profile_node(lhs: *const CpuProfileNode, rhs: *mut rt::c_void) -> bool { lhs.is_null() }

#[inline(always)]
pub unsafe fn cmp_eq_impl_isolate_group(lhs: *const IsolateGroup, rhs: *const IsolateGroup) -> bool {
    IsolateGroup::eq(lhs, rhs)
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_external_string_resource_base_external_one_byte_string_resource(
    lhs: *const ExternalStringResourceBase,
    rhs: *const ExternalOneByteStringResource,
) -> bool {
    lhs == rhs as *const ExternalStringResourceBase
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_external_string_resource_base_external_string_resource_base(
    lhs: *const ExternalStringResourceBase,
    rhs: *mut ExternalStringResourceBase,
) -> bool {
    lhs == rhs as *const ExternalStringResourceBase
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_time_delta(lhs: TimeDelta, rhs: TimeDelta) -> bool { lhs.eq(rhs) }

#[inline(always)]
pub unsafe fn cmp_eq_impl_object(lhs: TaggedObject, rhs: TaggedJSReceiver) -> bool { lhs.base.eq(rhs.base.base) }

#[inline(always)]
pub unsafe fn cmp_eq_impl_js_receiver(lhs: TaggedUnion<UnionMapTheHole>, rhs: Tagged<Map>) -> bool {
    lhs.base.base.eq(rhs.base.base)
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_context_id(lhs: RecorderContextId, rhs: RecorderContextId) -> bool { lhs.eq(rhs) }

#[inline(always)]
pub unsafe fn cmp_eq_impl_f64(lhs: f64, rhs: usize) -> bool { lhs == rhs as f64 }

#[inline(always)]
pub unsafe fn cmp_eq_impl_i32(lhs: i32, rhs: i8) -> bool { lhs == rhs as i32 }

#[inline(always)]
pub unsafe fn cmp_eq_impl_i64(lhs: i64, rhs: f64) -> bool { lhs as f64 == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_isize(lhs: isize, rhs: i64) -> bool { lhs as i64 == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_mutrtcvoid(lhs: *mut rt::c_void, rhs: *mut rt::c_void) -> bool {
    std::ptr::null_mut::<rt::c_void>() == std::ptr::null_mut::<rt::c_void>()
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_u8(lhs: u8, rhs: u16) -> bool { lhs as i32 == rhs as i32 }

#[inline(always)]
pub unsafe fn cmp_eq_impl_u32(lhs: u32, rhs: u8) -> bool { lhs == rhs as u32 }

#[inline(always)]
pub unsafe fn cmp_eq_impl_usize_usize(lhs: usize, rhs: *const optional<usize>) -> bool {
    crate::test_::cctest::copies::lib::optional::eq(&raw const lhs, rhs)
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_usize_u64(lhs: usize, rhs: u64) -> bool { lhs as u64 == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_source_type(lhs: CpuProfileNodeSourceType, rhs: CpuProfileNodeSourceType) -> bool {
    lhs == rhs
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_cpu_profile_source(lhs: CpuProfileSource, rhs: CpuProfileSource) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_cpu_profiling_status(lhs: CpuProfilingStatus, rhs: CpuProfilingStatus) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_embedder_state_tag(lhs: EmbedderStateTag, rhs: EmbedderStateTag) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_heap_graph_edge_type(lhs: HeapGraphEdgeType, rhs: HeapGraphEdgeType) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_heap_graph_node_type(lhs: HeapGraphNodeType, rhs: HeapGraphNodeType) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_log_event_status(lhs: LogEventStatus, rhs: LogEventStatus) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_promise_reject_event(lhs: PromiseRejectEvent, rhs: PromiseRejectEvent) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_module_status(lhs: ModuleStatus, rhs: ModuleStatus) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_regex_parser_status(lhs: RegexParserStatus, rhs: RegexParserStatus) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_stub_cache_table(lhs: StubCacheTable, rhs: StubCacheTable) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_ne_impl(lhs: InitializationState, rhs: InitializationState) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn cmp_ne_impl_lhs_heap_snapshot(lhs: *const HeapSnapshot, rhs: *const HeapSnapshot) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn cmp_ne_impl_lhs_promise_state(lhs: PromiseState, rhs: PromiseState) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn cmp_ne_impl_lhs_cpu_profile(lhs: *mut CpuProfile, rhs: *mut rt::c_void) -> bool { !lhs.is_null() }

#[inline(always)]
pub unsafe fn cmp_le_impl(lhs: i32, rhs: f64) -> bool { lhs as f64 <= rhs }

#[inline(always)]
pub unsafe fn cmp_lt_impl(lhs: StrongAlias<GCEpochTag, u32>, rhs: StrongAlias<GCEpochTag, u32>) -> bool {
    lt_strong_ordering_2(cmp(lhs, rhs), CmpUnspecifiedParam { _empty: 0 })
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_usize(lhs: i64, rhs: usize) -> bool { lhs >= 0 && lhs as u64 == rhs as u64 }

#[inline(always)]
pub unsafe fn cmp_eq_impl_context_id_2(lhs: isize, rhs: ContextId) -> bool { lhs >= 0 && lhs as usize == rhs as usize }

#[inline(always)]
pub unsafe fn cmp_eq_impl_u32_2(lhs: isize, rhs: u32) -> bool { lhs >= 0 && lhs as usize == rhs as usize }

#[inline(always)]
pub unsafe fn cmp_eq_impl_ir_opcode_value(lhs: i16, rhs: IrOpcodeValue) -> bool {
    lhs >= 0 && lhs as u16 as u32 == rhs as u32
}
