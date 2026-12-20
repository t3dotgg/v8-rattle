// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/allocation-site-inl.h, src/objects/allocation-site.h

use crate::instance_types;
use crate::include::v8_internal::{kHeapObjectTag, kHeapObjectTagMask, kNullAddress};
use crate::include::v8_source_location::SourceLocation;
use crate::src::base::bit_field::{BitField_ElementsKind_0_6, BitField_bool_6_1};
use crate::src::base::logging::V8_Fatal;
use crate::src::common::globals::{AcquireLoadTag, ReleaseStoreTag, allocation_site_update_mode};
use crate::src::copies::base::flags::Flags_DependencyGroup_u32;
use crate::src::copies::base::logging::CmpNEImpl_ElementsKind_ElementsKind;
use crate::src::copies::lib::__optional::optional::optional_DisallowSandboxAccess;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{DirectHandle_AllocationSite, DirectHandle_JSArray, DirectHandle_JSObject};
use crate::src::objects::casting::{
    Cast_AllocationSite_Object_Tagged, Cast_JSArray_JSObject_Tagged, Cast_JSObject_fdd8,
    Cast_Smi_Union_Smi_JSObject_Tagged,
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
    Tagged_AllocationSite, Tagged_DependentCode, Tagged_JSArray, Tagged_JSObject, Tagged_Object,
    Tagged_Union_Smi_AllocationSite, Tagged_Union_Smi_JSObject,
};
use crate::src::objects::tagged_field::{
    TaggedMember_DependentCode, TaggedMember_Union_Smi_AllocationSite, TaggedMember_Union_Smi_JSObject,
};
use crate::src::roots::roots::GetReadOnlyRoots;
use crate::src::utils::utils::PrintF;

impl AllocationSite {
    #[inline]
    pub unsafe fn transition_info_or_boilerplate(this: *const Self) -> Tagged_Union_Smi_JSObject {
        (*this).transition_info_or_boilerplate_.load()
    }

    #[inline]
    pub unsafe fn nested_site(this: *const Self) -> Tagged_Union_Smi_AllocationSite { (*this).nested_site_.load() }

    #[inline]
    pub unsafe fn set_nested_site(this: *mut Self, value: Tagged_Union_Smi_AllocationSite, mode: WriteBarrierMode) {
        TaggedMember_Union_Smi_AllocationSite::store(
            &raw mut (*this).nested_site_,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn dependent_code(this: *const Self) -> Tagged_DependentCode { (*this).dependent_code_.load() }

    #[inline]
    pub unsafe fn set_dependent_code(this: *mut Self, value: Tagged_DependentCode, mode: WriteBarrierMode) {
        TaggedMember_DependentCode::store(&raw mut (*this).dependent_code_, this as *mut HeapObject, value, mode);
    }

    #[inline]
    pub unsafe fn boilerplate(this: *const Self) -> Tagged_JSObject {
        Cast_JSObject_fdd8((*this).transition_info_or_boilerplate_.load(), SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn boilerplate_AcquireLoadTag(this: *const Self, tag: AcquireLoadTag) -> Tagged_JSObject {
        Cast_JSObject_fdd8(
            TaggedMember_Union_Smi_JSObject::Acquire_Load(&raw const (*this).transition_info_or_boilerplate_),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn set_boilerplate(
        this: *mut Self,
        value: Tagged_JSObject,
        tag: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_Union_Smi_JSObject::Release_Store(
            &raw mut (*this).transition_info_or_boilerplate_,
            this as *mut HeapObject,
            Tagged_Union_Smi_JSObject::new_JSObject(value),
            mode,
        );
    }

    #[inline]
    pub unsafe fn transition_info(this: *const Self) -> i32 {
        Cast_Smi_Union_Smi_JSObject_Tagged(
            TaggedMember_Union_Smi_JSObject::Acquire_Load(&raw const (*this).transition_info_or_boilerplate_),
            SourceLocation::CurrentIfDebug(),
        )
        .value()
    }

    #[inline]
    pub unsafe fn set_transition_info(this: *mut Self, value: i32) {
        TaggedMember_Union_Smi_JSObject::Release_Store(
            &raw mut (*this).transition_info_or_boilerplate_,
            this as *mut HeapObject,
            Tagged_Union_Smi_JSObject::new_Smi(Smi::FromInt(value)),
            SKIP_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn Initialize(this: *mut Self) {
        TaggedMember_Union_Smi_JSObject::store(
            &raw mut (*this).transition_info_or_boilerplate_,
            this as *mut HeapObject,
            Tagged_Union_Smi_JSObject::new_Smi(Smi::zero()),
            SKIP_WRITE_BARRIER,
        );
        Self::SetElementsKind(this, GetInitialFastElementsKind());
        Self::set_nested_site(this, Tagged_Union_Smi_AllocationSite::new_Smi(Smi::zero()), UPDATE_WRITE_BARRIER);
        Self::set_dependent_code(this, DependentCode::empty_dependent_code(&GetReadOnlyRoots()), SKIP_WRITE_BARRIER);
    }

    #[inline]
    pub unsafe fn GetElementsKind(this: *const Self) -> ElementsKind {
        BitField_ElementsKind_0_6::decode(Self::transition_info(this) as u32)
    }

    #[inline]
    pub unsafe fn SetElementsKind(this: *mut Self, kind: ElementsKind) {
        Self::set_transition_info(
            this,
            BitField_ElementsKind_0_6::update(Self::transition_info(this) as u32, kind) as i32,
        );
    }

    #[inline]
    pub unsafe fn IsSpeculationDisabled(this: *const Self) -> bool {
        BitField_bool_6_1::decode(Self::transition_info(this) as u32) as i32 == 1
    }

    #[inline]
    pub unsafe fn SetSpeculationDisabled(this: *mut Self) {
        Self::set_transition_info(this, BitField_bool_6_1::update(Self::transition_info(this) as u32, true) as i32);
    }

    #[inline]
    pub unsafe fn PointsToLiteral(this: *const Self) -> bool {
        let raw_value =
            TaggedMember_Union_Smi_JSObject::Acquire_Load(&raw const (*this).transition_info_or_boilerplate_).base;
        !HeapObject::IsSmi_Object(raw_value)
    }

    // We only need to create allocation site info if the boilerplate elements kind
    // can transition to a more general fast elements kind.
    #[inline]
    pub unsafe fn ShouldTrack(boilerplate_elements_kind: ElementsKind) -> bool {
        Self::ShouldTrack_ElementsKind(boilerplate_elements_kind, TERMINAL_FAST_ELEMENTS_KIND)
    }

    #[inline]
    pub unsafe fn CanTrack(type_: InstanceType) -> bool { type_ == instance_types::JS_ARRAY_TYPE }

    pub unsafe fn DigestTransitionFeedback_1(
        isolate: *mut Isolate,
        site: DirectHandle_AllocationSite,
        mut to_kind: ElementsKind,
    ) -> bool {
        let mut result: bool = false;
        if Self::PointsToLiteral(site.op_arrow().op_arrow().op_arrow())
            && IsJSArray_Tagged_HeapObject(Self::boilerplate(site.op_arrow().op_arrow().op_arrow()).base)
        {
            let boilerplate = DirectHandle_JSArray::new_Tagged_JSArray(
                Cast_JSArray_JSObject_Tagged(
                    Self::boilerplate(site.op_arrow().op_arrow().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            let kind = JSObject::GetElementsKind(boilerplate.op_arrow().op_arrow().op_arrow() as *const JSObject);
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
                        JSArray::length(boilerplate.op_arrow().op_arrow().op_arrow()).base,
                        &raw mut length
                    ),
                    V8_Fatal,
                    c"Object::ToArrayLength(boilerplate->length(), &length)"
                );
                if length <= Self::kMaximumArrayBytesToPretransition {
                    if 1 == allocation_site_update_mode::kCheckOnly {
                        return true;
                    }
                    if (*v8_flags.p()).trace_track_allocation_sites.to_bool() {
                        PrintF(
                            c"AllocationSite: JSArray %p boilerplate updated %s->%s\n".as_ptr(),
                            rt::va!(
                                HeapObject::ptr(site.op_arrow().op_arrow().op_arrow() as *const HeapObject)
                                    as *mut rt::c_void,
                                ElementsKindToString(kind),
                                ElementsKindToString(to_kind)
                            ),
                        );
                    }
                    let _cmp = CmpNEImpl_ElementsKind_ElementsKind(to_kind, DICTIONARY_ELEMENTS);
                    rt::check!(_cmp, V8_Fatal, c"to_kind != DICTIONARY_ELEMENTS");
                    JSObject::TransitionElementsKind(
                        isolate,
                        DirectHandle_JSObject::new_JSArray_DirectHandle_JSArray(boilerplate),
                        to_kind,
                    );
                    DependentCode::DeoptimizeDependencyGroups_AllocationSite(
                        isolate,
                        site.op_deref(),
                        Flags_DependencyGroup_u32::new_DependencyGroup(
                            DependentCode::kAllocationSiteTransitionChangedGroup,
                        ),
                    );
                    result = true;
                }
            }
        } else {
            // The AllocationSite is for a constructed Array.
            let kind = Self::GetElementsKind(site.op_arrow().op_arrow().op_arrow());
            // if kind is holey ensure that to_kind is as well.
            if IsHoleyElementsKind(kind) {
                to_kind = GetHoleyElementsKind(to_kind);
            }
            if IsMoreGeneralElementsKindTransition(kind, to_kind) {
                if 1 == allocation_site_update_mode::kCheckOnly {
                    return true;
                }
                if (*v8_flags.p()).trace_track_allocation_sites.to_bool() {
                    PrintF(
                        c"AllocationSite: JSArray %p site updated %s->%s\n".as_ptr(),
                        rt::va!(
                            HeapObject::ptr(site.op_arrow().op_arrow().op_arrow() as *const HeapObject)
                                as *mut rt::c_void,
                            ElementsKindToString(kind),
                            ElementsKindToString(to_kind)
                        ),
                    );
                }
                Self::SetElementsKind(site.op_arrow().op_arrow().op_arrow(), to_kind);
                DependentCode::DeoptimizeDependencyGroups_AllocationSite(
                    isolate,
                    site.op_deref(),
                    Flags_DependencyGroup_u32::new_DependencyGroup(
                        DependentCode::kAllocationSiteTransitionChangedGroup,
                    ),
                );
                result = true;
            }
        }
        result
    }

    pub unsafe fn DigestTransitionFeedback_0(
        isolate: *mut Isolate,
        site: DirectHandle_AllocationSite,
        mut to_kind: ElementsKind,
    ) -> bool {
        let mut result: bool = false;
        if Self::PointsToLiteral(site.op_arrow().op_arrow().op_arrow())
            && IsJSArray_Tagged_HeapObject(Self::boilerplate(site.op_arrow().op_arrow().op_arrow()).base)
        {
            let boilerplate = DirectHandle_JSArray::new_Tagged_JSArray(
                Cast_JSArray_JSObject_Tagged(
                    Self::boilerplate(site.op_arrow().op_arrow().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            let kind = JSObject::GetElementsKind(boilerplate.op_arrow().op_arrow().op_arrow() as *const JSObject);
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
                        JSArray::length(boilerplate.op_arrow().op_arrow().op_arrow()).base,
                        &raw mut length
                    ),
                    V8_Fatal,
                    c"Object::ToArrayLength(boilerplate->length(), &length)"
                );
                if length <= Self::kMaximumArrayBytesToPretransition {
                    if 0 == allocation_site_update_mode::kCheckOnly {
                        return true;
                    }
                    if (*v8_flags.p()).trace_track_allocation_sites.to_bool() {
                        PrintF(
                            c"AllocationSite: JSArray %p boilerplate updated %s->%s\n".as_ptr(),
                            rt::va!(
                                HeapObject::ptr(site.op_arrow().op_arrow().op_arrow() as *const HeapObject)
                                    as *mut rt::c_void,
                                ElementsKindToString(kind),
                                ElementsKindToString(to_kind)
                            ),
                        );
                    }
                    let _cmp = CmpNEImpl_ElementsKind_ElementsKind(to_kind, DICTIONARY_ELEMENTS);
                    rt::check!(_cmp, V8_Fatal, c"to_kind != DICTIONARY_ELEMENTS");
                    JSObject::TransitionElementsKind(
                        isolate,
                        DirectHandle_JSObject::new_JSArray_DirectHandle_JSArray(boilerplate),
                        to_kind,
                    );
                    DependentCode::DeoptimizeDependencyGroups_AllocationSite(
                        isolate,
                        site.op_deref(),
                        Flags_DependencyGroup_u32::new_DependencyGroup(
                            DependentCode::kAllocationSiteTransitionChangedGroup,
                        ),
                    );
                    result = true;
                }
            }
        } else {
            // The AllocationSite is for a constructed Array.
            let kind = Self::GetElementsKind(site.op_arrow().op_arrow().op_arrow());
            // if kind is holey ensure that to_kind is as well.
            if IsHoleyElementsKind(kind) {
                to_kind = GetHoleyElementsKind(to_kind);
            }
            if IsMoreGeneralElementsKindTransition(kind, to_kind) {
                if 0 == allocation_site_update_mode::kCheckOnly {
                    return true;
                }
                if (*v8_flags.p()).trace_track_allocation_sites.to_bool() {
                    PrintF(
                        c"AllocationSite: JSArray %p site updated %s->%s\n".as_ptr(),
                        rt::va!(
                            HeapObject::ptr(site.op_arrow().op_arrow().op_arrow() as *const HeapObject)
                                as *mut rt::c_void,
                            ElementsKindToString(kind),
                            ElementsKindToString(to_kind)
                        ),
                    );
                }
                Self::SetElementsKind(site.op_arrow().op_arrow().op_arrow(), to_kind);
                DependentCode::DeoptimizeDependencyGroups_AllocationSite(
                    isolate,
                    site.op_deref(),
                    Flags_DependencyGroup_u32::new_DependencyGroup(
                        DependentCode::kAllocationSiteTransitionChangedGroup,
                    ),
                );
                result = true;
            }
        }
        result
    }
}

impl AllocationSiteCache {
    #[inline]
    pub unsafe fn ComputeIndex(object: Tagged_JSArray) -> usize {
        let addr: usize = object.base.base.ptr();
        (addr.wrapping_shr(Self::kShift1 as u32) ^ addr.wrapping_shr(Self::kShift2 as u32)) & Self::kMask as usize
    }

    #[inline]
    pub unsafe fn Update(this: *mut Self, object: Tagged_JSArray, site: Tagged_AllocationSite) {
        let index = Self::ComputeIndex(object);
        *(&raw mut (*this).entries_ as *mut AllocationSiteCache_Entry).add(index) =
            AllocationSiteCache_Entry { object: object.base.base.ptr(), site: site.base.base.ptr() };
    }

    #[inline]
    pub unsafe fn Lookup(this: *const Self, object: Tagged_JSArray, site_out: *mut Tagged_AllocationSite) -> bool {
        let index = Self::ComputeIndex(object);
        let entry: *const AllocationSiteCache_Entry =
            (&raw const (*this).entries_ as *const AllocationSiteCache_Entry).add(index);
        if (*entry).object != object.base.base.ptr() {
            return false;
        }
        let site = (*entry).site;
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        rt::check!(
            (site as u32 as isize & kHeapObjectTagMask) == kHeapObjectTag as isize,
            V8_Fatal,
            c"(((static_cast<i::Tagged_t>(site) & ::i::kHeapObjectTagMask) == ::i::kHeapObjectTag))"
        );
        *site_out = Cast_AllocationSite_Object_Tagged(Tagged_Object::new_usize(site), SourceLocation::CurrentIfDebug());
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationSite {
    pub base: HeapObject,
    // Contains either a Smi-encoded bitfield or a boilerplate. If it's a Smi the
    // AllocationSite is for a constructed Array.
    pub transition_info_or_boilerplate_: TaggedMember_Union_Smi_JSObject,
    pub nested_site_: TaggedMember_Union_Smi_AllocationSite,
    pub dependent_code_: TaggedMember_DependentCode,
}

impl AllocationSite {
    pub const kMaximumArrayBytesToPretransition: u32 = 8 * 1024;
}

// Direct-mapped cache of (JSArray address -> AllocationSite address) for
// elements transition tracking. Cleared on every GC prologue.
//
// 256 entries (4 KB on 64-bit, 2 KB on 32-bit):
// - Size rationale: keeps per-Isolate footprint small and GC-prologue clearing
//   (`memset`) fast.
// - Low eviction rate: only CSA/runtime young JSArray allocations with an
//   active AllocationSite write to the cache, and ElementsKind transitions
//   typically follow allocation immediately. For batch allocations, only a
//   single surviving entry needs to hit to permanently generalize the site.
// - On collision/eviction: direct-mapped slots overwrite unconditionally. A tag
//   mismatch (`entry.object != object`) on lookup misses the cache, skipping
//   the speculative AllocationSite update for that instance while the JSArray
//   transitions its own map normally.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationSiteCache {
    pub entries_: [AllocationSiteCache_Entry; 256],
}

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
        (*this).entries_ = [AllocationSiteCache_Entry { object: kNullAddress, site: kNullAddress }; 256];
    }

    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
        rt::memset_inline(
            &raw mut (*this).entries_ as *mut rt::c_void,
            0i32,
            size_of::<[AllocationSiteCache_Entry; 256]>(),
        );
    }
}
