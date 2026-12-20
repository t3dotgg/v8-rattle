// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/allocation-site-inl.h, src/objects/allocation-site.h

use crate::instance_types;
use crate::include::v8_internal::{kHeapObjectTag, kHeapObjectTagMask, kNullAddress};
use crate::include::v8_source_location::SourceLocation;
use crate::src::base::bit_field::{BitField_NodeType_0_6, BitField_bool_6_1, base_kShift_185f4, base_kShift_1b599};
use crate::src::base::flags::Flags;
use crate::src::base::logging::{V8_Fatal, base_CmpNEImpl_T_T_425_e82cf};
use crate::src::common::globals::{AcquireLoadTag, ReleaseStoreTag, allocation_site_update_mode, kSystemPointerSize};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::DirectHandle;
use crate::src::objects::casting::{
    internal_Cast_T_SourceLocation_520_16ead, internal_Cast_T_SourceLocation_520_7b03b,
    internal_Cast_T_SourceLocation_520_d1ea1, internal_Cast_Tagged_Object_SourceLocation_520_19179,
};
use crate::src::objects::dependent_code::DependentCode;
use crate::src::objects::elements_kind::{
    DICTIONARY_ELEMENTS, ElementsKind, ElementsKindToString, GetHoleyElementsKind, GetInitialFastElementsKind,
    IsHoleyElementsKind, IsMoreGeneralElementsKindTransition, TERMINAL_FAST_ELEMENTS_KIND,
};
use crate::src::objects::heap_object::{HeapObject, IsJSArray_Tagged_HeapObject};
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::objects::{Object, SKIP_WRITE_BARRIER, UPDATE_WRITE_BARRIER, WriteBarrierMode};
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{
    Tagged_Object, Tagged_Union_Smi_AllocationSite, Tagged_Union_Smi_JSObject, internal_Tagged_c3d49,
};
use crate::src::objects::tagged_field::{
    TaggedMember, TaggedMember_Union_Smi_AllocationSite, TaggedMember_Union_Smi_JSObject,
};
use crate::src::objects::union::internal_Union_e13b5;
use crate::src::roots::roots::GetReadOnlyRoots;
use crate::src::utils::utils::PrintF;
use rt::offset_of;

impl AllocationSite {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn transition_info_or_boilerplate(this: *const Self) -> Tagged_Union_Smi_JSObject {
        (*this).transition_info_or_boilerplate_.internal_load_const_8b84d()
    }

    /// nested_site threads a list of sites that represent nested literals
    /// walked in a particular order. So [[1, 2], 1, 2] will have one
    /// nested_site, but [[1, 2], 3, [4]] will have a list of two.
    #[inline]
    pub unsafe fn nested_site(this: *const Self) -> Tagged_Union_Smi_AllocationSite {
        (*this).nested_site_.internal_load_const_8b84d()
    }

    #[inline]
    pub unsafe fn set_nested_site(this: *mut Self, value: Tagged_Union_Smi_AllocationSite, mode: WriteBarrierMode) {
        TaggedMember_Union_Smi_AllocationSite::internal_store_HeapObject_ptr_T_WriteBarrierMode_98433(
            &raw mut (*this).nested_site_,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn dependent_code(this: *const Self) -> internal_Tagged_c3d49<DependentCode> {
        (*this).dependent_code_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn set_dependent_code(
        this: *mut Self,
        value: internal_Tagged_c3d49<DependentCode>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<DependentCode>>::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).dependent_code_,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn boilerplate(this: *const Self) -> internal_Tagged_c3d49<JSObject> {
        internal_Cast_T_SourceLocation_520_7b03b::<internal_Union_e13b5<Smi, JSObject>, JSObject>(
            (*this).transition_info_or_boilerplate_.internal_load_const_8b84d(),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn boilerplate_AcquireLoadTag(
        this: *const Self,
        tag: AcquireLoadTag,
    ) -> internal_Tagged_c3d49<JSObject> {
        internal_Cast_T_SourceLocation_520_7b03b::<internal_Union_e13b5<Smi, JSObject>, JSObject>(
            TaggedMember_Union_Smi_JSObject::internal_Acquire_Load_const_749db(
                &raw const (*this).transition_info_or_boilerplate_,
            ),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn set_boilerplate(
        this: *mut Self,
        value: internal_Tagged_c3d49<JSObject>,
        tag: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_Union_Smi_JSObject::internal_Release_Store_HeapObject_ptr_T_WriteBarrierMode_b31c3(
            &raw mut (*this).transition_info_or_boilerplate_,
            this as *mut HeapObject,
            Tagged_Union_Smi_JSObject::internal_new_T_674_97d97::<JSObject>(value),
            mode,
        );
    }

    #[inline]
    pub unsafe fn transition_info(this: *const Self) -> i32 {
        internal_Cast_T_SourceLocation_520_16ead::<internal_Union_e13b5<Smi, JSObject>>(
            TaggedMember_Union_Smi_JSObject::internal_Acquire_Load_const_749db(
                &raw const (*this).transition_info_or_boilerplate_,
            ),
            SourceLocation::CurrentIfDebug(),
        )
        .value()
    }

    #[inline]
    pub unsafe fn set_transition_info(this: *mut Self, value: i32) {
        TaggedMember_Union_Smi_JSObject::internal_Release_Store_HeapObject_ptr_T_WriteBarrierMode_b31c3(
            &raw mut (*this).transition_info_or_boilerplate_,
            this as *mut HeapObject,
            Tagged_Union_Smi_JSObject::internal_new_Tagged_Smi_674_36c61(Smi::FromInt(value)),
            SKIP_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn Initialize(this: *mut Self) {
        TaggedMember_Union_Smi_JSObject::internal_store_HeapObject_ptr_T_WriteBarrierMode_98433(
            &raw mut (*this).transition_info_or_boilerplate_,
            this as *mut HeapObject,
            Tagged_Union_Smi_JSObject::internal_new_Tagged_Smi_674_36c61(Smi::zero()),
            SKIP_WRITE_BARRIER,
        );
        Self::SetElementsKind(this, GetInitialFastElementsKind());
        Self::set_nested_site(
            this,
            Tagged_Union_Smi_AllocationSite::internal_new_Tagged_Smi_674_36c61(Smi::zero()),
            UPDATE_WRITE_BARRIER,
        );
        Self::set_dependent_code(this, DependentCode::empty_dependent_code(&GetReadOnlyRoots()), SKIP_WRITE_BARRIER);
    }

    // Unused bits 7-30.

    #[inline]
    pub unsafe fn GetElementsKind(this: *const Self) -> ElementsKind {
        BitField_NodeType_0_6::base_decode_u32_b9b77::<{ BitField_NodeType_0_6::base_kMask_11a0e }, { base_kShift_185f4 }>(
            Self::transition_info(this) as u32,
        )
    }

    #[inline]
    pub unsafe fn SetElementsKind(this: *mut Self, kind: ElementsKind) {
        Self::set_transition_info(
            this,
            BitField_NodeType_0_6::base_update_u32_T_a3d73::<
                { BitField_NodeType_0_6::base_kMask_11a0e },
                { base_kShift_185f4 },
            >(Self::transition_info(this) as u32, kind) as i32,
        );
    }

    /// The IsSpeculationDisabled flag is only used for the Array constructor, and
    /// protects against deopt loops due to speculative optimizations.
    #[inline]
    pub unsafe fn IsSpeculationDisabled(this: *const Self) -> bool {
        BitField_bool_6_1::base_decode_u32_37bc9::<{ BitField_bool_6_1::base_kMask_f0941 }>(
            Self::transition_info(this) as u32
        ) as i32
            == 1
    }

    #[inline]
    pub unsafe fn SetSpeculationDisabled(this: *mut Self) {
        Self::set_transition_info(
            this,
            BitField_bool_6_1::update_u32_bool::<{ BitField_bool_6_1::base_kMask_f0941 }, { base_kShift_1b599 }>(
                Self::transition_info(this) as u32,
                true,
            ) as i32,
        );
    }

    #[inline]
    pub unsafe fn PointsToLiteral(this: *const Self) -> bool {
        let raw_value = TaggedMember_Union_Smi_JSObject::internal_Acquire_Load_const_749db(
            &raw const (*this).transition_info_or_boilerplate_,
        )
        .base;
        !HeapObject::IsSmi_Object(raw_value)
    }

    /// We only need to create allocation site info if the boilerplate elements kind
    /// can transition to a more general fast elements kind.
    #[inline]
    pub unsafe fn ShouldTrack(boilerplate_elements_kind: ElementsKind) -> bool {
        Self::ShouldTrack_ElementsKind(boilerplate_elements_kind, TERMINAL_FAST_ELEMENTS_KIND)
    }

    #[inline]
    pub unsafe fn CanTrack(type_: InstanceType) -> bool { type_ == instance_types::JS_ARRAY_TYPE }

    pub unsafe fn DigestTransitionFeedback<const UPDATE_OR_CHECK: i32>(
        isolate: *mut Isolate,
        site: DirectHandle<Self>,
        mut to_kind: ElementsKind,
    ) -> bool {
        let mut result = false;
        if Self::PointsToLiteral(site.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            && IsJSArray_Tagged_HeapObject(
                Self::boilerplate(site.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base,
            )
        {
            let boilerplate = DirectHandle::<JSArray>::internal_new_T_Isolate_ptr_439a9(
                internal_Cast_T_SourceLocation_520_d1ea1::<JSObject, JSArray>(
                    Self::boilerplate(site.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            let kind = JSObject::GetElementsKind(
                boilerplate.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSObject
            );
            // if kind is holey ensure that to_kind is as well.
            if IsHoleyElementsKind(kind) {
                to_kind = GetHoleyElementsKind(to_kind);
            }
            if IsMoreGeneralElementsKindTransition(kind, to_kind) {
                // If the array is huge, it's not likely to be defined in a local
                // function, so we shouldn't make new instances of it very often.
                let mut length: u32 = 0;
                rt::check!(
                    Object::ToArrayLength(
                        JSArray::length(boilerplate.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base,
                        &raw mut length
                    ),
                    V8_Fatal,
                    c"Object::ToArrayLength(boilerplate->length(), &length)"
                );
                if length <= Self::kMaximumArrayBytesToPretransition {
                    if UPDATE_OR_CHECK == allocation_site_update_mode::kCheckOnly {
                        return true;
                    }
                    if (*v8_flags.p()).trace_track_allocation_sites.to_bool() {
                        PrintF(
                            c"AllocationSite: JSArray %p boilerplate updated %s->%s\n".as_ptr(),
                            rt::va!(
                                HeapObject::ptr(
                                    site.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject
                                ) as *mut rt::c_void,
                                ElementsKindToString(kind),
                                ElementsKindToString(to_kind)
                            ),
                        );
                    }
                    let _cmp = base_CmpNEImpl_T_T_425_e82cf(to_kind, DICTIONARY_ELEMENTS);
                    rt::check!(_cmp, V8_Fatal, c"to_kind != DICTIONARY_ELEMENTS");
                    JSObject::TransitionElementsKind(
                        isolate,
                        DirectHandle::<JSObject>::new_T_669::<JSArray>(boilerplate),
                        to_kind,
                    );
                    DependentCode::DeoptimizeDependencyGroups_AllocationSite(
                        isolate,
                        site.internal_op_deref_const_6bcd5(),
                        <Flags<u32>>::base_new_T_a7beb(DependentCode::kAllocationSiteTransitionChangedGroup),
                    );
                    result = true;
                }
            }
        } else {
            // The AllocationSite is for a constructed Array.
            let kind = Self::GetElementsKind(site.op_arrow().internal_op_arrow_const_e867b().op_arrow());
            // if kind is holey ensure that to_kind is as well.
            if IsHoleyElementsKind(kind) {
                to_kind = GetHoleyElementsKind(to_kind);
            }
            if IsMoreGeneralElementsKindTransition(kind, to_kind) {
                if UPDATE_OR_CHECK == allocation_site_update_mode::kCheckOnly {
                    return true;
                }
                if (*v8_flags.p()).trace_track_allocation_sites.to_bool() {
                    PrintF(
                        c"AllocationSite: JSArray %p site updated %s->%s\n".as_ptr(),
                        rt::va!(
                            HeapObject::ptr(
                                site.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject
                            ) as *mut rt::c_void,
                            ElementsKindToString(kind),
                            ElementsKindToString(to_kind)
                        ),
                    );
                }
                Self::SetElementsKind(site.op_arrow().internal_op_arrow_const_e867b().op_arrow(), to_kind);
                DependentCode::DeoptimizeDependencyGroups_AllocationSite(
                    isolate,
                    site.internal_op_deref_const_6bcd5(),
                    <Flags<u32>>::base_new_T_a7beb(DependentCode::kAllocationSiteTransitionChangedGroup),
                );
                result = true;
            }
        }
        result
    }
}

// LINT.IfChange(AllocationSiteCache)
// The JSArray header must be at least as large as the low address bits that
// the AllocationSiteCache index computation shifts away.
const _: () = assert!(JSArray::kHeaderSize >= 1 << AllocationSiteCache::kShift1);

impl AllocationSiteCache {
    /// Maps a tagged JSArray address to a slot in [0, 255]:
    /// - `>> 3` drops bits [2:0] (tag bit 0 and sub-8B offset bits [2:1];
    ///   JSArray::kHeaderSize >= 16 even when kObjectAlignmentBits == 2), using
    ///   bits [10:3] to index 8-byte words across a 2 KB window.
    /// - `^ (addr >> 11)` XOR-folds bits [18:11] into [10:3] so 16-byte-strided
    ///   allocations (e.g. 16B empty JSArrays under pointer compression) flip bit
    ///   0 at 2 KB boundaries and populate odd as well as even slots, while
    ///   breaking power-of-two stride aliasing across a 512 KB range.
    /// - `& 0xff` masks to the 256-entry direct-mapped table.
    #[inline]
    pub unsafe fn ComputeIndex(object: internal_Tagged_c3d49<JSArray>) -> usize {
        let addr = object.base.base.ptr();
        ((addr >> Self::kShift1) ^ (addr >> Self::kShift2)) & Self::kMask as usize
    }

    #[inline]
    pub unsafe fn Update(
        this: *mut Self,
        object: internal_Tagged_c3d49<JSArray>,
        site: internal_Tagged_c3d49<AllocationSite>,
    ) {
        let index = Self::ComputeIndex(object);
        *(&raw mut (*this).entries_ as *mut AllocationSiteCache_Entry).add(index) =
            AllocationSiteCache_Entry { object: object.base.base.ptr(), site: site.base.base.ptr() };
    }

    #[inline]
    pub unsafe fn Lookup(
        this: *const Self,
        object: internal_Tagged_c3d49<JSArray>,
        site_out: *mut internal_Tagged_c3d49<AllocationSite>,
    ) -> bool {
        let index = Self::ComputeIndex(object);
        let entry = (&raw const (*this).entries_ as *const AllocationSiteCache_Entry).add(index);
        if (*entry).object != object.base.base.ptr() {
            return false;
        }
        let site = (*entry).site;
        rt::check!(
            (site as u32 as isize & kHeapObjectTagMask) == kHeapObjectTag as isize,
            V8_Fatal,
            c"(((static_cast<i::Tagged_t>(site) & ::i::kHeapObjectTagMask) == ::i::kHeapObjectTag))"
        );
        *site_out = internal_Cast_Tagged_Object_SourceLocation_520_19179::<AllocationSite>(
            Tagged_Object::new_usize(site),
            SourceLocation::CurrentIfDebug(),
        );
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationSite {
    pub base: HeapObject,
    /// Contains either a Smi-encoded bitfield or a boilerplate. If it's a Smi the
    /// AllocationSite is for a constructed Array.
    pub transition_info_or_boilerplate_: TaggedMember_Union_Smi_JSObject,
    pub nested_site_: TaggedMember_Union_Smi_AllocationSite,
    pub dependent_code_: TaggedMember<DependentCode>,
}

impl AllocationSite {
    pub const kMaximumArrayBytesToPretransition: u32 = 8 * 1024;
}

/// Direct-mapped cache of (JSArray address -> AllocationSite address) for
/// elements transition tracking. Cleared on every GC prologue.
///
/// 256 entries (4 KB on 64-bit, 2 KB on 32-bit):
/// - Size rationale: keeps per-Isolate footprint small and GC-prologue clearing
///   (`memset`) fast.
/// - Low eviction rate: only CSA/runtime young JSArray allocations with an
///   active AllocationSite write to the cache, and ElementsKind transitions
///   typically follow allocation immediately. For batch allocations, only a
///   single surviving entry needs to hit to permanently generalize the site.
/// - On collision/eviction: direct-mapped slots overwrite unconditionally. A tag
///   mismatch (`entry.object != object`) on lookup misses the cache, skipping
///   the speculative AllocationSite update for that instance while the JSArray
///   transitions its own map normally.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationSiteCache {
    pub entries_: [AllocationSiteCache_Entry; AllocationSiteCache::kSize as usize],
}
const _: () = assert!(size_of::<AllocationSiteCache_Entry>() == (2 * kSystemPointerSize) as usize);
const _: () = assert!(offset_of!(AllocationSiteCache_Entry, object) == 0);
const _: () = assert!(offset_of!(AllocationSiteCache_Entry, site) == kSystemPointerSize as usize);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationSiteCache_Entry {
    pub object: usize,
    pub site: usize,
}

impl AllocationSiteCache {
    pub const kSize: i32 = 256;

    pub const kMask: i32 = Self::kSize - 1;

    pub const kShift1: i32 = 3;

    pub const kShift2: i32 = 11;

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).entries_ =
            [AllocationSiteCache_Entry { object: kNullAddress, site: kNullAddress }; Self::kSize as usize];
    }

    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
        rt::memset_inline(
            &raw mut (*this).entries_ as *mut rt::c_void,
            0i32,
            size_of::<[AllocationSiteCache_Entry; Self::kSize as usize]>(),
        );
    }
}
