// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/oddball-predicates-inl.h

use crate::src::base::bounds::base_IsInRange_T_T_T_20_3e54d;
use crate::src::common::ptr_compr::{MainCage, V8HeapCompressionSchemeImpl};
use crate::src::objects::casting::TryCast_HeapObject_Object_Tagged;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::roots::roots::EarlyReadOnlyRoots;

#[inline(always)]
pub unsafe fn IsFalse_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    IsFalse(Tagged_Object::new_TaggedImpl_1_usize(obj.base))
}

#[inline(always)]
pub unsafe fn IsNull_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    IsNull(Tagged_Object::new_TaggedImpl_1_usize(obj.base))
}

#[inline(always)]
pub unsafe fn IsTrue_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    IsTrue(Tagged_Object::new_TaggedImpl_1_usize(obj.base))
}

#[inline(always)]
pub unsafe fn IsUndefined_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    IsUndefined(Tagged_Object::new_TaggedImpl_1_usize(obj.base))
}

#[inline]
pub unsafe fn IsArgumentsMarker_HeapObject_ptr(obj: *const HeapObject) -> bool {
    IsArgumentsMarker(Tagged_Object::new_HeapObject_ptr(obj))
}

#[inline]
pub unsafe fn IsBasicBlockCountersMarker_HeapObject_ptr(obj: *const HeapObject) -> bool {
    IsBasicBlockCountersMarker(Tagged_Object::new_HeapObject_ptr(obj))
}

#[inline(always)]
pub unsafe fn IsExceptionHole_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    IsExceptionHole(Tagged_Object::new_TaggedImpl_1_usize(obj.base))
}

#[inline]
pub unsafe fn IsExceptionHole_HeapObject_ptr(obj: *const HeapObject) -> bool {
    IsExceptionHole(Tagged_Object::new_HeapObject_ptr(obj))
}

#[inline]
pub unsafe fn IsHashTableHole_HeapObject_ptr(obj: *const HeapObject) -> bool {
    IsHashTableHole(Tagged_Object::new_HeapObject_ptr(obj))
}

#[inline(always)]
pub unsafe fn IsOptimizedOut_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    IsOptimizedOut(Tagged_Object::new_TaggedImpl_1_usize(obj.base))
}

#[inline]
pub unsafe fn IsOptimizedOut_HeapObject_ptr(obj: *const HeapObject) -> bool {
    IsOptimizedOut(Tagged_Object::new_HeapObject_ptr(obj))
}

#[inline]
pub unsafe fn IsPromiseHole_HeapObject_ptr(obj: *const HeapObject) -> bool {
    IsPromiseHole(Tagged_Object::new_HeapObject_ptr(obj))
}

#[inline]
pub unsafe fn IsPropertyCellHole_HeapObject_ptr(obj: *const HeapObject) -> bool {
    IsPropertyCellHole(Tagged_Object::new_HeapObject_ptr(obj))
}

#[inline]
pub unsafe fn IsSelfReferenceMarker_HeapObject_ptr(obj: *const HeapObject) -> bool {
    IsSelfReferenceMarker(Tagged_Object::new_HeapObject_ptr(obj))
}

#[inline]
pub unsafe fn IsStaleRegister_HeapObject_ptr(obj: *const HeapObject) -> bool {
    IsStaleRegister(Tagged_Object::new_HeapObject_ptr(obj))
}

#[inline]
pub unsafe fn IsTdzHole_HeapObject_ptr(obj: *const HeapObject) -> bool {
    IsTdzHole(Tagged_Object::new_HeapObject_ptr(obj))
}

#[inline]
pub unsafe fn IsTerminationException_HeapObject_ptr(obj: *const HeapObject) -> bool {
    IsTerminationException(Tagged_Object::new_HeapObject_ptr(obj))
}

#[inline(always)]
pub unsafe fn IsTheHole_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    IsTheHole(Tagged_Object::new_TaggedImpl_1_usize(obj.base))
}

#[inline]
pub unsafe fn IsTheHole_HeapObject_ptr(obj: *const HeapObject) -> bool {
    IsTheHole(Tagged_Object::new_HeapObject_ptr(obj))
}

#[inline(always)]
pub unsafe fn IsUninitializedHole_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    IsUninitializedHole(Tagged_Object::new_TaggedImpl_1_usize(obj.base))
}

#[inline]
pub unsafe fn IsUninitializedHole_HeapObject_ptr(obj: *const HeapObject) -> bool {
    IsUninitializedHole(Tagged_Object::new_HeapObject_ptr(obj))
}

#[inline(always)]
pub unsafe fn IsFalse(obj: Tagged_Object) -> bool {
    V8HeapCompressionSchemeImpl::<MainCage>::CompressObject(obj.base.ptr()) == crate::static_roots::FalseValue
}

#[inline(always)]
pub unsafe fn IsNull(obj: Tagged_Object) -> bool {
    V8HeapCompressionSchemeImpl::<MainCage>::CompressObject(obj.base.ptr()) == crate::static_roots::NullValue
}

#[inline(always)]
pub unsafe fn IsTrue(obj: Tagged_Object) -> bool {
    V8HeapCompressionSchemeImpl::<MainCage>::CompressObject(obj.base.ptr()) == crate::static_roots::TrueValue
}

#[inline(always)]
pub unsafe fn IsUndefined(obj: Tagged_Object) -> bool {
    V8HeapCompressionSchemeImpl::<MainCage>::CompressObject(obj.base.ptr()) == crate::static_roots::UndefinedValue
}

#[inline(always)]
pub unsafe fn IsUndefined_EarlyReadOnlyRoots(obj: Tagged_Object, roots: EarlyReadOnlyRoots) -> bool {
    V8HeapCompressionSchemeImpl::<MainCage>::CompressObject(obj.base.ptr()) == crate::static_roots::UndefinedValue
}

#[inline(always)]
pub unsafe fn IsArgumentsMarker(obj: Tagged_Object) -> bool {
    V8HeapCompressionSchemeImpl::<MainCage>::CompressObject(obj.base.ptr()) == crate::static_roots::ArgumentsMarker
}

#[inline(always)]
pub unsafe fn IsBasicBlockCountersMarker(obj: Tagged_Object) -> bool {
    V8HeapCompressionSchemeImpl::<MainCage>::CompressObject(obj.base.ptr())
        == crate::static_roots::BasicBlockCountersMarker
}

#[inline(always)]
pub unsafe fn IsExceptionHole(obj: Tagged_Object) -> bool {
    V8HeapCompressionSchemeImpl::<MainCage>::CompressObject(obj.base.ptr()) == crate::static_roots::Exception
}

#[inline(always)]
pub unsafe fn IsHashTableHole(obj: Tagged_Object) -> bool {
    V8HeapCompressionSchemeImpl::<MainCage>::CompressObject(obj.base.ptr()) == crate::static_roots::HashTableHoleValue
}

#[inline(always)]
pub unsafe fn IsOptimizedOut(obj: Tagged_Object) -> bool {
    V8HeapCompressionSchemeImpl::<MainCage>::CompressObject(obj.base.ptr()) == crate::static_roots::OptimizedOut
}

#[inline(always)]
pub unsafe fn IsPromiseHole(obj: Tagged_Object) -> bool {
    V8HeapCompressionSchemeImpl::<MainCage>::CompressObject(obj.base.ptr()) == crate::static_roots::PromiseHoleValue
}

#[inline(always)]
pub unsafe fn IsPropertyCellHole(obj: Tagged_Object) -> bool {
    V8HeapCompressionSchemeImpl::<MainCage>::CompressObject(obj.base.ptr())
        == crate::static_roots::PropertyCellHoleValue
}

#[inline(always)]
pub unsafe fn IsSelfReferenceMarker(obj: Tagged_Object) -> bool {
    V8HeapCompressionSchemeImpl::<MainCage>::CompressObject(obj.base.ptr()) == crate::static_roots::SelfReferenceMarker
}

#[inline(always)]
pub unsafe fn IsStaleRegister(obj: Tagged_Object) -> bool {
    V8HeapCompressionSchemeImpl::<MainCage>::CompressObject(obj.base.ptr()) == crate::static_roots::StaleRegister
}

#[inline(always)]
pub unsafe fn IsTdzHole(obj: Tagged_Object) -> bool {
    V8HeapCompressionSchemeImpl::<MainCage>::CompressObject(obj.base.ptr()) == crate::static_roots::TdzHoleValue
}

#[inline(always)]
pub unsafe fn IsTerminationException(obj: Tagged_Object) -> bool {
    V8HeapCompressionSchemeImpl::<MainCage>::CompressObject(obj.base.ptr()) == crate::static_roots::TerminationException
}

#[inline(always)]
pub unsafe fn IsTheHole(obj: Tagged_Object) -> bool {
    V8HeapCompressionSchemeImpl::<MainCage>::CompressObject(obj.base.ptr()) == crate::static_roots::TheHoleValue
}

#[inline(always)]
pub unsafe fn IsTheHole_EarlyReadOnlyRoots(obj: Tagged_Object, roots: EarlyReadOnlyRoots) -> bool {
    V8HeapCompressionSchemeImpl::<MainCage>::CompressObject(obj.base.ptr()) == crate::static_roots::TheHoleValue
}

#[inline(always)]
pub unsafe fn IsUninitializedHole(obj: Tagged_Object) -> bool {
    V8HeapCompressionSchemeImpl::<MainCage>::CompressObject(obj.base.ptr()) == crate::static_roots::UninitializedValue
}

#[inline(always)]
pub unsafe fn IsUndefinedContextCell(obj: Tagged_Object) -> bool {
    V8HeapCompressionSchemeImpl::<MainCage>::CompressObject(obj.base.ptr()) == crate::static_roots::UndefinedContextCell
}

#[inline]
pub unsafe fn IsAnyHoleNoSpaceCheck(obj: Tagged_HeapObject) -> bool {
    base_IsInRange_T_T_T_20_3e54d(obj.base.ptr() as u32, crate::static_roots::FirstHole, crate::static_roots::LastHole)
}

#[inline]
pub unsafe fn IsWasmNullNoSpaceCheck(obj: Tagged_HeapObject) -> bool {
    obj.base.ptr() as u32 == crate::static_roots::WasmNull
}

/// A wrapper around IsHole to make it easier to distinguish from specific hole
/// checks (e.g. IsTheHole).
#[inline(always)]
pub unsafe fn IsAnyHole(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsAnyHole_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsAnyHole_Tagged_HeapObject(mut obj: Tagged_HeapObject) -> bool {
    if IsAnyHoleNoSpaceCheck(obj) {
        if !TaggedImpl::<1, usize>::IsInMainCageBase(&raw mut obj.base) {
            return false;
        }
        return true;
    }
    false
}

#[inline(always)]
pub unsafe fn IsWasmNull(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsWasmNull_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsWasmNull_Tagged_HeapObject(mut obj: Tagged_HeapObject) -> bool {
    if IsWasmNullNoSpaceCheck(obj) {
        // Compressed object tests need to be done on a matching compression scheme.
        // WasmNull is always in the main cage's RO space. If the object is in a
        // different cage, IsWasmNullNoSpaceCheck may have returned a false positive
        // due to address aliasing.
        //
        // Only check this after the WasmNull check succeeds, to make it cheaper in
        // the common case that things aren't nulls.
        if !TaggedImpl::<1, usize>::IsInMainCageBase(&raw mut obj.base) {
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
pub unsafe fn IsInaccessible(obj: Tagged_HeapObject) -> bool {
    // For now, only WasmNull has an inaccessible map, so this function only
    // serves to document why we're checking for WasmNull in some places.
    // More objects may be added here in the future.
    IsWasmNull_Tagged_HeapObject(obj)
}

#[inline(always)]
pub unsafe fn IsNullOrUndefined(obj: Tagged_Object) -> bool { IsNull(obj) || IsUndefined(obj) }
