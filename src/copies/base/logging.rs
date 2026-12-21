// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/logging.h

use crate::lib::compare::{CmpUnspecifiedParam, ge};
use crate::lib::map::{MapIteratorJitAllocation, MapIteratorU8Ptr, eq, ne};
use crate::lib::tuple::tuple_2;
use crate::src::base::logging;
use crate::src::base::address_region::AddressRegion;
use crate::src::base::flags::Flags;
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::thread_id::ThreadId;
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::x64::register_x64::{Register, XMMRegister, YMMRegister};
use crate::src::common::globals::HeapObjectReferenceType;
use crate::src::compiler::backend::register_allocator::LifetimePosition;
use crate::src::compiler::turboshaft::{representations, utils};
use crate::src::compiler::turboshaft::representations::RegisterRepresentation;
use crate::src::compiler::turboshaft::utils::any_of;
use crate::src::compiler::use_info::Truncation;
use crate::src::deoptimizer::translated_state::TranslatedFrameIterator;
use crate::src::heap::memory_chunk::MemoryChunkFlag;
use crate::src::objects::compressed_slots::CompressedMaybeObjectSlot;
use crate::src::objects::contexts::ContextField;
use crate::src::objects::field_type::FieldType;
use crate::src::objects::hole::TheHole;
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::map::Map;
use crate::src::objects::oddball::Null;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::{SharedFunctionInfo, SharedFunctionInfoInlineability};
use crate::src::objects::slots::FullMaybeObjectSlot;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{
    ReadOnly, Tagged, TaggedHeapObject, TaggedObject, TaggedReadOnly, TaggedSmi, TaggedUnion, TaggedWeak, Weak,
};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::union::{JSPrototype, MaybeObject};
use crate::src::regexp::regexp_nodes::Node;
use crate::src::wasm::value_type::{CanonicalValueType, IndependentValueType, ModuleTypeIndex, ValueType};
use rt::{Place as _, Ptr, Text as _};

#[inline(always)]
pub unsafe fn cmp_eq_impl(lhs: MapIteratorU8Ptr, rhs: MapIteratorU8Ptr) -> bool { eq(lhs, rhs) }

#[inline(always)]
pub unsafe fn cmp_eq_impl_lhs_address_region(lhs: AddressRegion, rhs: AddressRegion) -> bool { lhs.eq(rhs) }

#[inline(always)]
pub unsafe fn cmp_eq_impl_lhs_memory_chunk_flag(
    lhs: Flags<MemoryChunkFlag, usize>,
    rhs: Flags<MemoryChunkFlag, usize>,
) -> bool {
    lhs.eq(rhs)
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_lhs_thread_id(lhs: ThreadId, rhs: ThreadId) -> bool { lhs.eq(rhs) }

#[inline(always)]
pub unsafe fn cmp_eq_impl_lhs_full_maybe_object_slot(lhs: FullMaybeObjectSlot, rhs: FullMaybeObjectSlot) -> bool {
    lhs.eq(rhs.base)
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_lhs_internal_index(lhs: InternalIndex, rhs: InternalIndex) -> bool { lhs.eq(rhs) }

#[inline(always)]
pub unsafe fn cmp_eq_impl_lhs_machine_type(lhs: MachineType, rhs: MachineType) -> bool { lhs.eq(rhs) }

#[inline(always)]
pub unsafe fn cmp_eq_impl_lhs_heap_object(lhs: TaggedHeapObject, rhs: Tagged<Script>) -> bool {
    lhs.base.eq(rhs.base.base)
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_lhs_js_function(lhs: Tagged<JSFunction>, rhs: TaggedObject) -> bool {
    lhs.base.base.eq(rhs.base)
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_lhs_js_object(lhs: Tagged<JSObject>, rhs: TaggedUnion<JSPrototype>) -> bool {
    lhs.base.base.eq(rhs.base.base)
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_lhs_map(lhs: Tagged<Map>, rhs: TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>) -> bool {
    lhs.base.base.eq(rhs.base.base.base)
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_lhs_field_type(lhs: TaggedObject, rhs: Tagged<FieldType, TaggedObject>) -> bool {
    lhs.eq(rhs.base.base)
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_lhs_object_map(lhs: TaggedObject, rhs: Tagged<Map>) -> bool { lhs.eq(rhs.base.base) }

#[inline(always)]
pub unsafe fn cmp_eq_impl_lhs_object_object(lhs: TaggedObject, rhs: TaggedObject) -> bool { lhs.eq(rhs.base) }

#[inline(always)]
pub unsafe fn cmp_eq_impl_lhs_object_null(
    lhs: TaggedObject,
    rhs: TaggedReadOnly<ReadOnly<Null>, Tagged<Null>>,
) -> bool {
    lhs.eq(rhs.base.base.base)
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_lhs_shared_function_info_2(lhs: TaggedObject, rhs: Tagged<SharedFunctionInfo>) -> bool {
    lhs.eq(rhs.base.base)
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_lhs_object_smi(lhs: TaggedObject, rhs: TaggedSmi) -> bool { lhs.eq(rhs.base) }

#[inline(always)]
pub unsafe fn cmp_eq_impl_lhs_the_hole(
    lhs: TaggedReadOnly<ReadOnly<TheHole>, Tagged<TheHole>>,
    rhs: TaggedObject,
) -> bool {
    lhs.base.base.base.eq(rhs.base)
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_lhs_maybe_object(
    lhs: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    rhs: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
) -> bool {
    lhs.eq(rhs.base)
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_lhs_shared_function_info(
    lhs: TaggedWeak<Weak<SharedFunctionInfo>>,
    rhs: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
) -> bool {
    lhs.eq(rhs.base)
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_lhs_translated_frame_iterator(
    lhs: TranslatedFrameIterator,
    rhs: TranslatedFrameIterator,
) -> bool {
    lhs.eq(rhs)
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_lhs_xmm_register(lhs: XMMRegister, rhs: XMMRegister) -> bool { lhs.eq(rhs.base) }

#[inline(always)]
pub unsafe fn cmp_eq_impl_lhs_ymm_register(lhs: YMMRegister, rhs: YMMRegister) -> bool { lhs.eq(rhs.base.base) }

#[inline(always)]
pub unsafe fn cmp_eq_impl_lhs_truncation(lhs: Truncation, rhs: Truncation) -> bool { lhs.eq(rhs) }

#[inline(always)]
pub unsafe fn cmp_eq_impl_lhs_register_representation(
    lhs: RegisterRepresentation,
    rhs: RegisterRepresentation,
) -> bool {
    representations::eq(lhs.base, rhs.base)
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_lhs_canonical_value_type(lhs: CanonicalValueType, rhs: CanonicalValueType) -> bool {
    lhs.eq(rhs)
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_lhs_module_type_index(lhs: ModuleTypeIndex, rhs: ModuleTypeIndex) -> bool { lhs.eq(rhs) }

#[inline(always)]
pub unsafe fn cmp_eq_impl_lhs_value_type(lhs: ValueType, rhs: IndependentValueType) -> bool { rhs.eq(lhs) }

#[inline(always)]
pub unsafe fn cmp_eq_impl_lhs_shared_function_info_inlineability(
    lhs: SharedFunctionInfoInlineability,
    rhs: any_of<tuple_2<Ptr<SharedFunctionInfoInlineability>, Ptr<SharedFunctionInfoInlineability>>>,
) -> bool {
    utils::eq(lhs, rhs)
}

#[inline(always)]
pub unsafe fn cmp_ne_impl_usize(lhs: MapIteratorJitAllocation, rhs: MapIteratorJitAllocation) -> bool { ne(lhs, rhs) }

#[inline(always)]
pub unsafe fn cmp_ne_impl_register(lhs: Register, rhs: Register) -> bool { lhs.ne(rhs.base) }

#[inline(always)]
pub unsafe fn cmp_ne_impl_string(lhs: Tagged<String>, rhs: Tagged<String>) -> bool { lhs.base.base.ne(rhs.base.base) }

#[inline(always)]
pub unsafe fn cmp_ne_impl_ptrrtcvoid(lhs: Ptr<rt::c_void>, rhs: Ptr<Node>) -> bool { !rhs.is_null() }

#[cfg(not(feature = "libv8.so"))]
#[inline(always)]
pub unsafe fn cmp_ne_impl_fn(
    lhs: Option<unsafe fn(*mut rt::c_void, usize, usize) -> usize>,
    rhs: Option<unsafe fn(*mut rt::c_void, usize, usize) -> usize>,
) -> bool {
    rt::fn_address(lhs) != rt::fn_address(rhs)
}

#[inline(always)]
pub unsafe fn cmp_le_impl(lhs: CompressedMaybeObjectSlot, rhs: CompressedMaybeObjectSlot) -> bool { lhs.le(rhs.base) }

#[inline(always)]
pub unsafe fn cmp_lt_impl(lhs: LifetimePosition, rhs: LifetimePosition) -> bool { lhs.lt(rhs) }

#[inline(always)]
pub unsafe fn cmp_ge_impl(lhs: TimeDelta, rhs: TimeDelta) -> bool {
    ge(lhs.cmp(rhs), CmpUnspecifiedParam { _empty: 0 })
}

#[inline(always)]
pub unsafe fn cmp_gt_impl(lhs: LifetimePosition, rhs: LifetimePosition) -> bool { lhs.gt(rhs) }

#[inline(always)]
pub unsafe fn cmp_eq_impl_i32(lhs: i32, rhs: u16) -> bool { lhs >= 0 && lhs as u32 == rhs as u32 }

#[inline(always)]
pub unsafe fn cmp_lt_impl_i32_u32(lhs: i32, rhs: u32) -> bool { lhs < 0 || (lhs as u32) < rhs }

#[inline(always)]
pub unsafe fn cmp_lt_impl_i32_usize(lhs: i32, rhs: usize) -> bool { lhs < 0 || (lhs as u32 as usize) < rhs }

#[inline(always)]
pub unsafe fn cmp_lt_impl_i32_context_field(lhs: i32, rhs: ContextField) -> bool {
    lhs < 0 || (lhs as u32) < rhs as u32
}

#[inline(always)]
pub unsafe fn cmp_le_impl_i32_u8(lhs: i32, rhs: u8) -> bool { lhs <= 0 || lhs as u32 <= rhs as u32 }

#[inline(always)]
pub unsafe fn cmp_le_impl_i32_u32(lhs: i32, rhs: u32) -> bool { lhs <= 0 || lhs as u32 <= rhs }

#[inline(always)]
pub unsafe fn cmp_le_impl_i32_u16(lhs: i32, rhs: u16) -> bool { lhs <= 0 || lhs as u32 <= rhs as u32 }

#[inline(always)]
pub unsafe fn cmp_ne_impl_i32(lhs: i32, rhs: u32) -> bool { !logging::cmp_eq_impl_i32(lhs, rhs) }

#[inline(always)]
pub unsafe fn cmp_eq_impl_u16(lhs: u16, rhs: i32) -> bool { cmp_eq_impl_i32(rhs, lhs) }

#[inline(always)]
pub unsafe fn cmp_ne_impl_u32(lhs: u32, rhs: i32) -> bool { cmp_ne_impl_i32(rhs, lhs) }

#[inline(always)]
pub unsafe fn cmp_ge_impl_u32(lhs: u32, rhs: i32) -> bool { cmp_le_impl_i32_u32(rhs, lhs) }

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/copies/base/logging.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
