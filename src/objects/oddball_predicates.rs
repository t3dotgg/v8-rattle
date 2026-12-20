// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/oddball-predicates-inl.h

use crate::src::base::bounds::is_in_range_2;
use crate::src::common::globals::HeapObjectReferenceType;
use crate::src::common::ptr_compr::{MainCage, V8HeapCompressionSchemeImpl};
use crate::src::objects::casting::try_cast;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::Object;
use crate::src::objects::tagged::{TaggedHeapObject, TaggedObject};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::roots::roots::EarlyReadOnlyRoots;

#[inline(always)]
pub unsafe fn is_false(obj: TaggedHeapObject) -> bool { is_false_object(TaggedObject::from_tagged_impl(obj.base)) }

#[inline(always)]
pub unsafe fn is_null(obj: TaggedHeapObject) -> bool { is_null_object(TaggedObject::from_tagged_impl(obj.base)) }

#[inline(always)]
pub unsafe fn is_true(obj: TaggedHeapObject) -> bool { is_true_object(TaggedObject::from_tagged_impl(obj.base)) }

#[inline(always)]
pub unsafe fn is_undefined(obj: TaggedHeapObject) -> bool {
    is_undefined_object(TaggedObject::from_tagged_impl(obj.base))
}

#[inline]
pub unsafe fn is_arguments_marker(obj: *const HeapObject) -> bool {
    is_arguments_marker_object(TaggedObject::from_heap_object(obj))
}

#[inline]
pub unsafe fn is_basic_block_counters_marker(obj: *const HeapObject) -> bool {
    is_basic_block_counters_marker_object(TaggedObject::from_heap_object(obj))
}

#[inline(always)]
pub unsafe fn is_exception_hole_tagged(obj: TaggedHeapObject) -> bool {
    is_exception_hole_object(TaggedObject::from_tagged_impl(obj.base))
}

#[inline]
pub unsafe fn is_exception_hole(obj: *const HeapObject) -> bool {
    is_exception_hole_object(TaggedObject::from_heap_object(obj))
}

#[inline]
pub unsafe fn is_hash_table_hole(obj: *const HeapObject) -> bool {
    is_hash_table_hole_object(TaggedObject::from_heap_object(obj))
}

#[inline(always)]
pub unsafe fn is_optimized_out_tagged(obj: TaggedHeapObject) -> bool {
    is_optimized_out_object(TaggedObject::from_tagged_impl(obj.base))
}

#[inline]
pub unsafe fn is_optimized_out(obj: *const HeapObject) -> bool {
    is_optimized_out_object(TaggedObject::from_heap_object(obj))
}

#[inline]
pub unsafe fn is_promise_hole(obj: *const HeapObject) -> bool {
    is_promise_hole_object(TaggedObject::from_heap_object(obj))
}

#[inline]
pub unsafe fn is_property_cell_hole(obj: *const HeapObject) -> bool {
    is_property_cell_hole_object(TaggedObject::from_heap_object(obj))
}

#[inline]
pub unsafe fn is_self_reference_marker(obj: *const HeapObject) -> bool {
    is_self_reference_marker_object(TaggedObject::from_heap_object(obj))
}

#[inline]
pub unsafe fn is_stale_register(obj: *const HeapObject) -> bool {
    is_stale_register_object(TaggedObject::from_heap_object(obj))
}

#[inline]
pub unsafe fn is_tdz_hole(obj: *const HeapObject) -> bool { is_tdz_hole_object(TaggedObject::from_heap_object(obj)) }

#[inline]
pub unsafe fn is_termination_exception(obj: *const HeapObject) -> bool {
    is_termination_exception_object(TaggedObject::from_heap_object(obj))
}

#[inline(always)]
pub unsafe fn is_the_hole_tagged(obj: TaggedHeapObject) -> bool {
    is_the_hole_object(TaggedObject::from_tagged_impl(obj.base))
}

#[inline]
pub unsafe fn is_the_hole(obj: *const HeapObject) -> bool { is_the_hole_object(TaggedObject::from_heap_object(obj)) }

#[inline(always)]
pub unsafe fn is_uninitialized_hole_tagged(obj: TaggedHeapObject) -> bool {
    is_uninitialized_hole_object(TaggedObject::from_tagged_impl(obj.base))
}

#[inline]
pub unsafe fn is_uninitialized_hole(obj: *const HeapObject) -> bool {
    is_uninitialized_hole_object(TaggedObject::from_heap_object(obj))
}

#[inline(always)]
pub unsafe fn is_false_object(obj: TaggedObject) -> bool {
    V8HeapCompressionSchemeImpl::<MainCage>::compress_object(obj.base.ptr()) == crate::static_roots::FalseValue
}

#[inline(always)]
pub unsafe fn is_null_object(obj: TaggedObject) -> bool {
    V8HeapCompressionSchemeImpl::<MainCage>::compress_object(obj.base.ptr()) == crate::static_roots::NullValue
}

#[inline(always)]
pub unsafe fn is_true_object(obj: TaggedObject) -> bool {
    V8HeapCompressionSchemeImpl::<MainCage>::compress_object(obj.base.ptr()) == crate::static_roots::TrueValue
}

#[inline(always)]
pub unsafe fn is_undefined_object(obj: TaggedObject) -> bool {
    V8HeapCompressionSchemeImpl::<MainCage>::compress_object(obj.base.ptr()) == crate::static_roots::UndefinedValue
}

#[inline(always)]
pub unsafe fn is_undefined_object_with_roots(obj: TaggedObject, roots: EarlyReadOnlyRoots) -> bool {
    V8HeapCompressionSchemeImpl::<MainCage>::compress_object(obj.base.ptr()) == crate::static_roots::UndefinedValue
}

#[inline(always)]
pub unsafe fn is_arguments_marker_object(obj: TaggedObject) -> bool {
    V8HeapCompressionSchemeImpl::<MainCage>::compress_object(obj.base.ptr()) == crate::static_roots::ArgumentsMarker
}

#[inline(always)]
pub unsafe fn is_basic_block_counters_marker_object(obj: TaggedObject) -> bool {
    V8HeapCompressionSchemeImpl::<MainCage>::compress_object(obj.base.ptr())
        == crate::static_roots::BasicBlockCountersMarker
}

#[inline(always)]
pub unsafe fn is_exception_hole_object(obj: TaggedObject) -> bool {
    V8HeapCompressionSchemeImpl::<MainCage>::compress_object(obj.base.ptr()) == crate::static_roots::Exception
}

#[inline(always)]
pub unsafe fn is_hash_table_hole_object(obj: TaggedObject) -> bool {
    V8HeapCompressionSchemeImpl::<MainCage>::compress_object(obj.base.ptr()) == crate::static_roots::HashTableHoleValue
}

#[inline(always)]
pub unsafe fn is_optimized_out_object(obj: TaggedObject) -> bool {
    V8HeapCompressionSchemeImpl::<MainCage>::compress_object(obj.base.ptr()) == crate::static_roots::OptimizedOut
}

#[inline(always)]
pub unsafe fn is_promise_hole_object(obj: TaggedObject) -> bool {
    V8HeapCompressionSchemeImpl::<MainCage>::compress_object(obj.base.ptr()) == crate::static_roots::PromiseHoleValue
}

#[inline(always)]
pub unsafe fn is_property_cell_hole_object(obj: TaggedObject) -> bool {
    V8HeapCompressionSchemeImpl::<MainCage>::compress_object(obj.base.ptr())
        == crate::static_roots::PropertyCellHoleValue
}

#[inline(always)]
pub unsafe fn is_self_reference_marker_object(obj: TaggedObject) -> bool {
    V8HeapCompressionSchemeImpl::<MainCage>::compress_object(obj.base.ptr()) == crate::static_roots::SelfReferenceMarker
}

#[inline(always)]
pub unsafe fn is_stale_register_object(obj: TaggedObject) -> bool {
    V8HeapCompressionSchemeImpl::<MainCage>::compress_object(obj.base.ptr()) == crate::static_roots::StaleRegister
}

#[inline(always)]
pub unsafe fn is_tdz_hole_object(obj: TaggedObject) -> bool {
    V8HeapCompressionSchemeImpl::<MainCage>::compress_object(obj.base.ptr()) == crate::static_roots::TdzHoleValue
}

#[inline(always)]
pub unsafe fn is_termination_exception_object(obj: TaggedObject) -> bool {
    V8HeapCompressionSchemeImpl::<MainCage>::compress_object(obj.base.ptr())
        == crate::static_roots::TerminationException
}

#[inline(always)]
pub unsafe fn is_the_hole_object(obj: TaggedObject) -> bool {
    V8HeapCompressionSchemeImpl::<MainCage>::compress_object(obj.base.ptr()) == crate::static_roots::TheHoleValue
}

#[inline(always)]
pub unsafe fn is_the_hole_object_with_roots(obj: TaggedObject, roots: EarlyReadOnlyRoots) -> bool {
    V8HeapCompressionSchemeImpl::<MainCage>::compress_object(obj.base.ptr()) == crate::static_roots::TheHoleValue
}

#[inline(always)]
pub unsafe fn is_uninitialized_hole_object(obj: TaggedObject) -> bool {
    V8HeapCompressionSchemeImpl::<MainCage>::compress_object(obj.base.ptr()) == crate::static_roots::UninitializedValue
}

#[inline(always)]
pub unsafe fn is_undefined_context_cell(obj: TaggedObject) -> bool {
    V8HeapCompressionSchemeImpl::<MainCage>::compress_object(obj.base.ptr())
        == crate::static_roots::UndefinedContextCell
}

#[inline]
pub unsafe fn is_any_hole_no_space_check(obj: TaggedHeapObject) -> bool {
    is_in_range_2(obj.base.ptr() as u32, crate::static_roots::FirstHole, crate::static_roots::LastHole)
}

#[inline]
pub unsafe fn is_wasm_null_no_space_check(obj: TaggedHeapObject) -> bool {
    obj.base.ptr() as u32 == crate::static_roots::WasmNull
}

/// A wrapper around is_hole to make it easier to distinguish from specific hole
/// checks (e.g. IsTheHole).
#[inline(always)]
pub unsafe fn is_any_hole(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<TaggedObject, TaggedHeapObject, HeapObject, Object, (), (), (), (), (), (), false>(obj, &raw mut ho)
        && is_any_hole_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_any_hole_heap_object(mut obj: TaggedHeapObject) -> bool {
    if is_any_hole_no_space_check(obj) {
        if !TaggedImpl::<{ HeapObjectReferenceType::STRONG as i32 }, usize>::is_in_main_cage_base(&raw mut obj.base) {
            return false;
        }
        return true;
    }
    false
}

#[inline(always)]
pub unsafe fn is_wasm_null(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<TaggedObject, TaggedHeapObject, HeapObject, Object, (), (), (), (), (), (), false>(obj, &raw mut ho)
        && is_wasm_null_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_wasm_null_heap_object(mut obj: TaggedHeapObject) -> bool {
    if is_wasm_null_no_space_check(obj) {
        // Compressed object tests need to be done on a matching compression scheme.
        // WasmNull is always in the main cage's RO space. If the object is in a
        // different cage, is_wasm_null_no_space_check may have returned a false positive
        // due to address aliasing.
        //
        // Only check this after the WasmNull check succeeds, to make it cheaper in
        // the common case that things aren't nulls.
        if !TaggedImpl::<{ HeapObjectReferenceType::STRONG as i32 }, usize>::is_in_main_cage_base(&raw mut obj.base) {
            // Object is not in main cage, so it can't be WasmNull (which is in RO
            // space which is in the main cage).
            return false;
        }
        return true;
    }
    false
}

/// Returns true if {obj} is entirely unmapped, so even its map cannot be read.
#[inline]
pub unsafe fn is_inaccessible(obj: TaggedHeapObject) -> bool {
    // For now, only WasmNull has an inaccessible map, so this function only
    // serves to document why we're checking for WasmNull in some places.
    // More objects may be added here in the future.
    is_wasm_null_heap_object(obj)
}

#[inline(always)]
pub unsafe fn is_null_or_undefined(obj: TaggedObject) -> bool { is_null_object(obj) || is_undefined_object(obj) }
