// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/allocation-site-inl.h, src/objects/allocation-site.h

use crate::instance_types;
use crate::include::v8_internal::{HEAP_OBJECT_TAG, HEAP_OBJECT_TAG_MASK, NULL_ADDRESS};
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_6, BitField};
use crate::src::base::flags::Flags;
use crate::src::base::logging::{check, v8_fatal};
use crate::src::common::globals::{AcquireLoadTag, AllocationSiteUpdateMode, ReleaseStoreTag, SYSTEM_POINTER_SIZE};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::DirectHandle;
use crate::src::objects::casting::cast;
use crate::src::objects::dependent_code::DependentCode;
use crate::src::objects::elements_kind::{
    ElementsKind, elements_kind_to_string, get_holey_elements_kind, get_initial_fast_elements_kind,
    is_holey_elements_kind, is_more_general_elements_kind_transition,
};
use crate::src::objects::heap_object::{HeapObject, is_js_array_heap_object};
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedSmi, TaggedUnion};
use crate::src::objects::tagged_field::TaggedMember;
use crate::src::objects::union::Union;
use crate::src::roots::roots::get_read_only_roots;
use crate::src::sandbox::check::sbxcheck;
use crate::src::utils::utils::printf;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::objects::heap_object::is_js_array, src::objects::heap_object::is_js_object};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationSite {
    pub base: HeapObject,
    /// Contains either a Smi-encoded bitfield or a boilerplate. If it's a Smi the
    /// AllocationSite is for a constructed Array.
    pub transition_info_or_boilerplate: TaggedMember<Union<Smi, JSObject>>,
    pub nested_site: TaggedMember<Union<Smi, AllocationSite>>,
    pub dependent_code: TaggedMember<DependentCode>,
}

rt::derives!(AllocationSite, base: HeapObject);

impl AllocationSite {
    pub const MAXIMUM_ARRAY_BYTES_TO_PRETRANSITION: u32 = 8 * 1024;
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
    pub entries: [AllocationSiteCacheEntry; AllocationSiteCache::SIZE as usize],
}
const _: () = assert!(size_of::<AllocationSiteCacheEntry>() == (2 * SYSTEM_POINTER_SIZE) as usize);
const _: () = assert!(offset_of!(AllocationSiteCacheEntry, object) == 0);
const _: () = assert!(offset_of!(AllocationSiteCacheEntry, site) == SYSTEM_POINTER_SIZE as usize);
const _: () =
    assert!(AllocationSiteCache::SIZE > 0 && (AllocationSiteCache::SIZE & (AllocationSiteCache::SIZE - 1)) == 0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationSiteCacheEntry {
    pub object: usize,
    pub site: usize,
}

impl AllocationSiteCache {
    pub const SIZE: i32 = 256;

    pub const MASK: i32 = Self::SIZE - 1;

    pub const SHIFT1: i32 = 3;

    pub const SHIFT2: i32 = 11;

    #[inline]
    pub unsafe fn construct(&self) {
        self.m().entries = [AllocationSiteCacheEntry { object: NULL_ADDRESS, site: NULL_ADDRESS }; Self::SIZE as usize];
    }

    #[inline]
    pub unsafe fn clear(&self) {
        rt::memset_inline(
            self.entries.p().cast::<rt::c_void>(),
            0i32,
            size_of::<[AllocationSiteCacheEntry; Self::SIZE as usize]>(),
        );
    }
}

impl AllocationSite {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn transition_info_or_boilerplate(&self) -> TaggedUnion<Union<Smi, JSObject>, TaggedObject> {
        self.transition_info_or_boilerplate.load_3()
    }

    /// nested_site threads a list of sites that represent nested literals
    /// walked in a particular order. So [[1, 2], 1, 2] will have one
    /// nested_site, but [[1, 2], 3, [4]] will have a list of two.
    #[inline]
    pub unsafe fn nested_site(&self) -> TaggedUnion<Union<Smi, Self>, TaggedObject> { self.nested_site.load_3() }

    #[inline]
    pub unsafe fn set_nested_site(&self, value: TaggedUnion<Union<Smi, Self>, TaggedObject>, mode: WriteBarrierMode) {
        self.nested_site.store_heap_object_ptr_2(self.p().cast(), value, mode);
    }

    #[inline]
    pub unsafe fn dependent_code(&self) -> Tagged<DependentCode> { self.dependent_code.load() }

    #[inline]
    pub unsafe fn set_dependent_code(&self, value: Tagged<DependentCode>, mode: WriteBarrierMode) {
        self.dependent_code.store(self.p().cast(), value, mode);
    }

    #[inline]
    // DCHECK(points_to_literal());
    pub unsafe fn boilerplate(&self) -> Tagged<JSObject> {
        cast::<JSObject, Union<Smi, JSObject>, _, _>(self.transition_info_or_boilerplate.load_3())
    }

    #[inline]
    // DCHECK(points_to_literal());
    pub unsafe fn boilerplate_with_tag(&self, tag: AcquireLoadTag) -> Tagged<JSObject> {
        cast::<JSObject, Union<Smi, JSObject>, _, _>(
            self.transition_info_or_boilerplate.acquire_load::<TaggedUnion<Union<Smi, JSObject>, TaggedObject>>(),
        )
    }

    #[inline]
    pub unsafe fn set_boilerplate(&self, value: Tagged<JSObject>, tag: ReleaseStoreTag, mode: WriteBarrierMode) {
        self.transition_info_or_boilerplate.release_store(
            self.p().cast(),
            TaggedUnion::<Union<Smi, JSObject>, TaggedObject>::from_tagged(value),
            mode,
        );
    }

    #[inline]
    // DCHECK(!points_to_literal());
    pub unsafe fn transition_info(&self) -> i32 {
        cast::<Smi, Union<Smi, JSObject>, _, TaggedSmi>(
            self.transition_info_or_boilerplate.acquire_load::<TaggedUnion<Union<Smi, JSObject>, TaggedObject>>(),
        )
        .value()
    }

    #[inline]
    pub unsafe fn set_transition_info(&self, value: i32) {
        rt::dcheck!(!self.points_to_literal());
        self.transition_info_or_boilerplate.release_store(
            self.p().cast(),
            TaggedUnion::<Union<Smi, JSObject>, TaggedObject>::from_tagged_smi(Smi::from_int(value)),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn initialize(&self) {
        self.transition_info_or_boilerplate.store_heap_object_ptr_2(
            self.p().cast(),
            TaggedUnion::<Union<Smi, JSObject>, TaggedObject>::from_tagged_smi(Smi::zero()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        self.set_elements_kind(get_initial_fast_elements_kind());
        self.set_nested_site(TaggedUnion::from_tagged_smi(Smi::zero()), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        self.set_dependent_code(
            DependentCode::empty_dependent_code(Ptr::to(&mut get_read_only_roots())),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
    }

    // Unused bits 7-30.

    #[inline]
    pub unsafe fn get_elements_kind(&self) -> ElementsKind {
        <BitField<ElementsKind, 0, 6>>::decode::<
            { <BitField<ElementsKind, 0, 6>>::MASK_ELEMENTS_KIND },
            { BIT_FIELD_SHIFT_0 },
        >(self.transition_info() as u32)
    }

    #[inline]
    pub unsafe fn set_elements_kind(&self, kind: ElementsKind) {
        self.set_transition_info(<BitField<ElementsKind, 0, 6>>::update::<
            { <BitField<ElementsKind, 0, 6>>::MASK_ELEMENTS_KIND },
            0,
            { BIT_FIELD_SHIFT_0 },
        >(self.transition_info() as u32, kind) as i32);
    }

    /// The is_speculation_disabled flag is only used for the Array constructor, and
    /// protects against deopt loops due to speculative optimizations.
    #[inline]
    pub unsafe fn is_speculation_disabled(&self) -> bool {
        <BitField<bool, 6, 1>>::decode::<{ <BitField<bool, 6, 1>>::MASK_BOOL }>(self.transition_info() as u32) as i32
            == 1
    }

    #[inline]
    pub unsafe fn set_speculation_disabled(&self) {
        self.set_transition_info(<BitField<bool, 6, 1>>::update::<
            { <BitField<bool, 6, 1>>::MASK_BOOL },
            0,
            { BIT_FIELD_SHIFT_6 },
        >(self.transition_info() as u32, true) as i32);
    }

    #[inline]
    pub unsafe fn points_to_literal(&self) -> bool {
        let raw_value =
            self.transition_info_or_boilerplate.acquire_load::<TaggedUnion<Union<Smi, JSObject>, TaggedObject>>().base;
        rt::dcheck!(!HeapObject::is_smi_object(raw_value) == (is_js_array(raw_value) || is_js_object(raw_value)));
        !HeapObject::is_smi_object(raw_value)
    }

    /// We only need to create allocation site info if the boilerplate elements kind
    /// can transition to a more general fast elements kind.
    #[inline]
    pub unsafe fn should_track(boilerplate_elements_kind: ElementsKind) -> bool {
        Self::should_track_with_to(boilerplate_elements_kind, ElementsKind::TERMINAL_FAST_ELEMENTS_KIND)
    }

    #[inline]
    pub unsafe fn can_track(type_: InstanceType) -> bool {
        if !true {
            return false;
        }
        type_ == instance_types::JS_ARRAY_TYPE
    }

    pub unsafe fn digest_transition_feedback<const UPDATE_OR_CHECK: i32>(
        isolate: Ptr<Isolate>,
        site: DirectHandle<Self>,
        mut to_kind: ElementsKind,
    ) -> bool {
        let mut result = false;
        if site.points_to_literal() && is_js_array_heap_object(site.boilerplate().base) {
            let boilerplate = <DirectHandle<JSArray>>::with_object(
                cast::<JSArray, JSObject, _, Tagged<JSArray>>(site.boilerplate()),
                isolate,
            );
            let kind = boilerplate.get_elements_kind();
            // if kind is holey ensure that to_kind is as well.
            if is_holey_elements_kind(kind) {
                to_kind = get_holey_elements_kind(to_kind);
            }
            if is_more_general_elements_kind_transition(kind, to_kind) {
                // If the array is huge, it's not likely to be defined in a local
                // function, so we shouldn't make new instances of it very often.
                let mut length: u32 = 0;
                check!(
                    Object::to_array_length(boilerplate.length().base, length.p()),
                    c"Object::ToArrayLength(boilerplate->length(), &length)"
                );
                if length <= Self::MAXIMUM_ARRAY_BYTES_TO_PRETRANSITION {
                    if UPDATE_OR_CHECK == AllocationSiteUpdateMode::CheckOnly as i32 {
                        return true;
                    }
                    if V8_FLAGS.trace_track_allocation_sites.to_value() {
                        printf(
                            c"AllocationSite: JSArray %p boilerplate updated %s->%s\n".p(),
                            rt::va!(
                                Ptr::new(site.ptr() as *mut rt::c_void),
                                elements_kind_to_string(kind),
                                elements_kind_to_string(to_kind)
                            ),
                        );
                    }
                    let _cmp = !matches!(to_kind, ElementsKind::DICTIONARY_ELEMENTS);
                    rt::check!(_cmp, v8_fatal, c"to_kind != DICTIONARY_ELEMENTS");
                    JSObject::transition_elements_kind(
                        isolate,
                        DirectHandle::from_direct_handle_js_array(boilerplate),
                        to_kind,
                    );
                    DependentCode::deoptimize_dependency_groups_tagged_allocation_site(
                        isolate,
                        site.deref(),
                        Flags::from_flag(DependentCode::ALLOCATION_SITE_TRANSITION_CHANGED_GROUP),
                    );
                    result = true;
                }
            }
        } else {
            // The AllocationSite is for a constructed Array.
            let kind = site.get_elements_kind();
            // if kind is holey ensure that to_kind is as well.
            if is_holey_elements_kind(kind) {
                to_kind = get_holey_elements_kind(to_kind);
            }
            if is_more_general_elements_kind_transition(kind, to_kind) {
                if UPDATE_OR_CHECK == AllocationSiteUpdateMode::CheckOnly as i32 {
                    return true;
                }
                if V8_FLAGS.trace_track_allocation_sites.to_value() {
                    printf(
                        c"AllocationSite: JSArray %p site updated %s->%s\n".p(),
                        rt::va!(
                            Ptr::new(site.ptr() as *mut rt::c_void),
                            elements_kind_to_string(kind),
                            elements_kind_to_string(to_kind)
                        ),
                    );
                }
                site.set_elements_kind(to_kind);
                DependentCode::deoptimize_dependency_groups_tagged_allocation_site(
                    isolate,
                    site.deref(),
                    Flags::from_flag(DependentCode::ALLOCATION_SITE_TRANSITION_CHANGED_GROUP),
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
const _: () = assert!(JSArray::HEADER_SIZE >= 1 << AllocationSiteCache::SHIFT1);

impl AllocationSiteCache {
    /// Maps a tagged JSArray address to a slot in [0, 255]:
    /// - `>> 3` drops bits [2:0] (tag bit 0 and sub-8B offset bits [2:1];
    ///   JSArray::HEADER_SIZE >= 16 even when OBJECT_ALIGNMENT_BITS == 2), using
    ///   bits [10:3] to index 8-byte words across a 2 KB window.
    /// - `^ (addr >> 11)` XOR-folds bits [18:11] into [10:3] so 16-byte-strided
    ///   allocations (e.g. 16B empty JSArrays under pointer compression) flip bit
    ///   0 at 2 KB boundaries and populate odd as well as even slots, while
    ///   breaking power-of-two stride aliasing across a 512 KB range.
    /// - `& 0xff` masks to the 256-entry direct-mapped table.
    #[inline]
    pub unsafe fn compute_index(object: Tagged<JSArray>) -> usize {
        let addr = object.base.base.ptr();
        ((addr >> Self::SHIFT1) ^ (addr >> Self::SHIFT2)) & Self::MASK as usize
    }

    #[inline]
    pub unsafe fn update(&self, object: Tagged<JSArray>, site: Tagged<AllocationSite>) {
        let index = Self::compute_index(object);
        *self.entries.p().cast::<AllocationSiteCacheEntry>().add(index).m() =
            AllocationSiteCacheEntry { object: object.base.base.ptr(), site: site.base.base.ptr() };
    }

    #[inline]
    pub unsafe fn lookup(&self, object: Tagged<JSArray>, site_out: Ptr<Tagged<AllocationSite>>) -> bool {
        let index = Self::compute_index(object);
        let entry = self.entries.p().cast::<AllocationSiteCacheEntry>().add(index);
        if entry.object != object.base.base.ptr() {
            return false;
        }
        let site = entry.site;
        sbxcheck!(
            (site as u32 as isize & HEAP_OBJECT_TAG_MASK) == HEAP_OBJECT_TAG as isize,
            c"(((static_cast<i::Tagged_t>(site) & ::i::kHeapObjectTagMask) == ::i::kHeapObjectTag))"
        );
        *site_out.m() = cast::<AllocationSite, Object, _, _>(TaggedObject::with_usize(site));
        true
    }
}
