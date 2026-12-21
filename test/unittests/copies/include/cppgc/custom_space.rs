// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/custom-space.h

use std::marker::PhantomData;
use std::ptr;
use crate::include::cppgc::custom_space::{CustomSpace, CustomSpaceBase, CustomSpaceIndex, CustomSpaceVtable};
use crate::test_::unittests::heap::cppgc::compactor_unittest;
use crate::test_::unittests::heap::cppgc::allocation_unittest::CompactableCustomSpaceForSampler;
use crate::test_::unittests::heap::cppgc::custom_spaces_unittest::{
    CompactableCustomSpace, CustomSpace1, CustomSpace2, DefaultCompactableCustomSpace, NotCompactableCustomSpace,
};
use crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest;
use crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::CustomSpaceForTest;
use rt::{Place as _, Ptr, Text as _};

impl CustomSpace<CompactableCustomSpace> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: CustomSpaceBase::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(CUSTOM_SPACE_COMPACTABLE_CUSTOM_SPACE_VTABLE));
        this
    }
}

impl CustomSpace<compactor_unittest::CompactableCustomSpace> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: CustomSpaceBase::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(CUSTOM_SPACE_COMPACTABLE_CUSTOM_SPACE_3_VTABLE));
        this
    }
}

impl CustomSpace<unified_heap_snapshot_unittest::CompactableCustomSpace> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: CustomSpaceBase::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(CUSTOM_SPACE_COMPACTABLE_CUSTOM_SPACE_2_VTABLE));
        this
    }
}

impl CustomSpace<CompactableCustomSpaceForSampler> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: CustomSpaceBase::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(CUSTOM_SPACE_COMPACTABLE_CUSTOM_SPACE_FOR_SAMPLER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn get_custom_space_index_compactable_custom_space_for_sampler(&self) -> CustomSpaceIndex {
        CompactableCustomSpaceForSampler::SPACE_INDEX
    }
}

impl CustomSpace<CustomSpace1> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: CustomSpaceBase::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(CUSTOM_SPACE_CUSTOM_SPACE1_VTABLE));
        this
    }
}

impl CustomSpace<CustomSpace2> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: CustomSpaceBase::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(CUSTOM_SPACE_CUSTOM_SPACE2_VTABLE));
        this
    }
}

impl CustomSpace<CustomSpaceForTest> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: CustomSpaceBase::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(CUSTOM_SPACE_CUSTOM_SPACE_FOR_TEST_VTABLE));
        this
    }
}

impl CustomSpace<DefaultCompactableCustomSpace> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: CustomSpaceBase::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(CUSTOM_SPACE_DEFAULT_COMPACTABLE_CUSTOM_SPACE_VTABLE));
        this
    }
}

impl CustomSpace<NotCompactableCustomSpace> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: CustomSpaceBase::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(CUSTOM_SPACE_NOT_COMPACTABLE_CUSTOM_SPACE_VTABLE));
        this
    }
}

/// Compaction is only supported on spaces that manually manage slots
/// recording.
pub const SUPPORTS_COMPACTION: bool = false;

/// Base class custom spaces should directly inherit from. The class inheriting
/// from `CustomSpace` must define `SPACE_INDEX` as unique space index. These
/// indices need for form a sequence starting at 0.
///
/// Example:
/// \code
/// class CustomSpace1 : public CustomSpace<CustomSpace1> {
/// public:
///  static constexpr CustomSpaceIndex SPACE_INDEX = 0;
/// };
/// class CustomSpace2 : public CustomSpace<CustomSpace2> {
/// public:
///  static constexpr CustomSpaceIndex SPACE_INDEX = 1;
/// };
/// \endcode
pub static CUSTOM_SPACE_COMPACTABLE_CUSTOM_SPACE_3_VTABLE: rt::Const<(
    rt::VTable<CustomSpaceVtable<compactor_unittest::CompactableCustomSpace>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CustomSpaceVtable::<compactor_unittest::CompactableCustomSpace> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        get_custom_space_index: |p0| unsafe {
            (*p0).get_custom_space_index::<{ compactor_unittest::CompactableCustomSpace::SPACE_INDEX }>()
        },
        is_compactable: |p0| unsafe {
            (*p0).is_compactable::<{ compactor_unittest::CompactableCustomSpace::SUPPORTS_COMPACTION }>()
        },
        _of: PhantomData,
    },
},));

pub static CUSTOM_SPACE_COMPACTABLE_CUSTOM_SPACE_2_VTABLE: rt::Const<(
    rt::VTable<CustomSpaceVtable<unified_heap_snapshot_unittest::CompactableCustomSpace>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CustomSpaceVtable::<unified_heap_snapshot_unittest::CompactableCustomSpace> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        get_custom_space_index: |p0| unsafe {
            (*p0).get_custom_space_index::<{ unified_heap_snapshot_unittest::CompactableCustomSpace::SPACE_INDEX }>()
        },
        is_compactable: |p0| unsafe {
            (*p0).is_compactable::<{ unified_heap_snapshot_unittest::CompactableCustomSpace::SUPPORTS_COMPACTION }>()
        },
        _of: PhantomData,
    },
},));

pub static CUSTOM_SPACE_COMPACTABLE_CUSTOM_SPACE_VTABLE: rt::Const<(
    rt::VTable<CustomSpaceVtable<CompactableCustomSpace>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CustomSpaceVtable::<CompactableCustomSpace> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        get_custom_space_index: |p0| unsafe {
            (*p0).get_custom_space_index::<{ CompactableCustomSpace::SPACE_INDEX }>()
        },
        is_compactable: |p0| unsafe { (*p0).is_compactable::<{ CompactableCustomSpace::SUPPORTS_COMPACTION }>() },
        _of: PhantomData,
    },
},));

pub static CUSTOM_SPACE_COMPACTABLE_CUSTOM_SPACE_FOR_SAMPLER_VTABLE: rt::Const<(
    rt::VTable<CustomSpaceVtable<CompactableCustomSpaceForSampler>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CustomSpaceVtable::<CompactableCustomSpaceForSampler> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        get_custom_space_index: |p0| unsafe { (*p0).get_custom_space_index_compactable_custom_space_for_sampler() },
        is_compactable: |p0| unsafe {
            (*p0).is_compactable::<{ CompactableCustomSpaceForSampler::SUPPORTS_COMPACTION }>()
        },
        _of: PhantomData,
    },
},));

pub static CUSTOM_SPACE_CUSTOM_SPACE1_VTABLE: rt::Const<(rt::VTable<CustomSpaceVtable<CustomSpace1>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CustomSpaceVtable::<CustomSpace1> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            get_custom_space_index: |p0| unsafe { (*p0).get_custom_space_index::<{ CustomSpace1::SPACE_INDEX }>() },
            is_compactable: |p0| unsafe { (*p0).is_compactable::<{ SUPPORTS_COMPACTION }>() },
            _of: PhantomData,
        },
    },));

pub static CUSTOM_SPACE_CUSTOM_SPACE2_VTABLE: rt::Const<(rt::VTable<CustomSpaceVtable<CustomSpace2>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CustomSpaceVtable::<CustomSpace2> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            get_custom_space_index: |p0| unsafe { (*p0).get_custom_space_index::<{ CustomSpace2::SPACE_INDEX }>() },
            is_compactable: |p0| unsafe { (*p0).is_compactable::<{ SUPPORTS_COMPACTION }>() },
            _of: PhantomData,
        },
    },));

pub static CUSTOM_SPACE_CUSTOM_SPACE_FOR_TEST_VTABLE: rt::Const<(rt::VTable<CustomSpaceVtable<CustomSpaceForTest>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CustomSpaceVtable::<CustomSpaceForTest> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            get_custom_space_index: |p0| unsafe {
                (*p0).get_custom_space_index::<{ CustomSpaceForTest::SPACE_INDEX }>()
            },
            is_compactable: |p0| unsafe { (*p0).is_compactable::<{ SUPPORTS_COMPACTION }>() },
            _of: PhantomData,
        },
    },));

pub static CUSTOM_SPACE_DEFAULT_COMPACTABLE_CUSTOM_SPACE_VTABLE: rt::Const<(
    rt::VTable<CustomSpaceVtable<DefaultCompactableCustomSpace>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CustomSpaceVtable::<DefaultCompactableCustomSpace> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        get_custom_space_index: |p0| unsafe {
            (*p0).get_custom_space_index::<{ DefaultCompactableCustomSpace::SPACE_INDEX }>()
        },
        is_compactable: |p0| unsafe { (*p0).is_compactable::<{ SUPPORTS_COMPACTION }>() },
        _of: PhantomData,
    },
},));

pub static CUSTOM_SPACE_NOT_COMPACTABLE_CUSTOM_SPACE_VTABLE: rt::Const<(
    rt::VTable<CustomSpaceVtable<NotCompactableCustomSpace>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CustomSpaceVtable::<NotCompactableCustomSpace> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        get_custom_space_index: |p0| unsafe {
            (*p0).get_custom_space_index::<{ NotCompactableCustomSpace::SPACE_INDEX }>()
        },
        is_compactable: |p0| unsafe { (*p0).is_compactable::<{ NotCompactableCustomSpace::SUPPORTS_COMPACTION }>() },
        _of: PhantomData,
    },
},));
