// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/custom-space.h

use crate::include::cppgc::custom_space::{CustomSpace, CustomSpaceBase, CustomSpaceIndex, CustomSpace_2};
use crate::test_::unittests::heap::cppgc::compactor_unittest;
use crate::test_::unittests::heap::cppgc::allocation_unittest::CompactableCustomSpaceForSampler;
use crate::test_::unittests::heap::cppgc::custom_spaces_unittest::{
    CompactableCustomSpace, CustomSpace1, CustomSpace2, DefaultCompactableCustomSpace, NotCompactableCustomSpace,
};
use crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest;
use crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::CustomSpaceForTest;

impl CustomSpace<CompactableCustomSpace> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: CustomSpaceBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const CUSTOM_SPACE_COMPACTABLE_CUSTOM_SPACE_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CustomSpaceBase::destroy(this as *mut CustomSpaceBase); }

    #[inline]
    pub unsafe fn get_custom_space_index(this: *const Self) -> CustomSpaceIndex {
        CustomSpaceIndex::new(CompactableCustomSpace::SPACE_INDEX)
    }

    #[inline]
    pub unsafe fn is_compactable(this: *const Self) -> bool { CompactableCustomSpace::SUPPORTS_COMPACTION }
}

impl CustomSpace<compactor_unittest::CompactableCustomSpace> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: CustomSpaceBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const CUSTOM_SPACE_COMPACTABLE_CUSTOM_SPACE_3_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CustomSpaceBase::destroy(this as *mut CustomSpaceBase); }

    #[inline]
    pub unsafe fn get_custom_space_index(this: *const Self) -> CustomSpaceIndex {
        CustomSpaceIndex::new(compactor_unittest::CompactableCustomSpace::SPACE_INDEX)
    }

    #[inline]
    pub unsafe fn is_compactable(this: *const Self) -> bool {
        compactor_unittest::CompactableCustomSpace::SUPPORTS_COMPACTION
    }
}

impl CustomSpace<unified_heap_snapshot_unittest::CompactableCustomSpace> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: CustomSpaceBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const CUSTOM_SPACE_COMPACTABLE_CUSTOM_SPACE_2_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CustomSpaceBase::destroy(this as *mut CustomSpaceBase); }

    #[inline]
    pub unsafe fn get_custom_space_index(this: *const Self) -> CustomSpaceIndex {
        CustomSpaceIndex::new(unified_heap_snapshot_unittest::CompactableCustomSpace::SPACE_INDEX)
    }

    #[inline]
    pub unsafe fn is_compactable(this: *const Self) -> bool {
        unified_heap_snapshot_unittest::CompactableCustomSpace::SUPPORTS_COMPACTION
    }
}

impl CustomSpace<CompactableCustomSpaceForSampler> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: CustomSpaceBase::new(), _of: std::marker::PhantomData };
        this.base.vptr =
            &raw const CUSTOM_SPACE_COMPACTABLE_CUSTOM_SPACE_FOR_SAMPLER_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CustomSpaceBase::destroy(this as *mut CustomSpaceBase); }

    #[inline]
    pub unsafe fn get_custom_space_index(this: *const Self) -> CustomSpaceIndex {
        CompactableCustomSpaceForSampler::SPACE_INDEX
    }

    #[inline]
    pub unsafe fn is_compactable(this: *const Self) -> bool { CompactableCustomSpaceForSampler::SUPPORTS_COMPACTION }
}

impl CustomSpace<CustomSpace1> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: CustomSpaceBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const CUSTOM_SPACE_CUSTOM_SPACE1_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CustomSpaceBase::destroy(this as *mut CustomSpaceBase); }

    #[inline]
    pub unsafe fn get_custom_space_index(this: *const Self) -> CustomSpaceIndex {
        CustomSpaceIndex::new(CustomSpace1::SPACE_INDEX)
    }

    #[inline]
    pub unsafe fn is_compactable(this: *const Self) -> bool { SUPPORTS_COMPACTION }
}

impl CustomSpace<CustomSpace2> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: CustomSpaceBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const CUSTOM_SPACE_CUSTOM_SPACE2_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CustomSpaceBase::destroy(this as *mut CustomSpaceBase); }

    #[inline]
    pub unsafe fn get_custom_space_index(this: *const Self) -> CustomSpaceIndex {
        CustomSpaceIndex::new(CustomSpace2::SPACE_INDEX)
    }

    #[inline]
    pub unsafe fn is_compactable(this: *const Self) -> bool { SUPPORTS_COMPACTION }
}

impl CustomSpace<CustomSpaceForTest> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: CustomSpaceBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const CUSTOM_SPACE_CUSTOM_SPACE_FOR_TEST_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CustomSpaceBase::destroy(this as *mut CustomSpaceBase); }

    #[inline]
    pub unsafe fn get_custom_space_index(this: *const Self) -> CustomSpaceIndex {
        CustomSpaceIndex::new(CustomSpaceForTest::SPACE_INDEX)
    }

    #[inline]
    pub unsafe fn is_compactable(this: *const Self) -> bool { SUPPORTS_COMPACTION }
}

impl CustomSpace<DefaultCompactableCustomSpace> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: CustomSpaceBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const CUSTOM_SPACE_DEFAULT_COMPACTABLE_CUSTOM_SPACE_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CustomSpaceBase::destroy(this as *mut CustomSpaceBase); }

    #[inline]
    pub unsafe fn get_custom_space_index(this: *const Self) -> CustomSpaceIndex {
        CustomSpaceIndex::new(DefaultCompactableCustomSpace::SPACE_INDEX)
    }

    #[inline]
    pub unsafe fn is_compactable(this: *const Self) -> bool { SUPPORTS_COMPACTION }
}

impl CustomSpace<NotCompactableCustomSpace> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: CustomSpaceBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const CUSTOM_SPACE_NOT_COMPACTABLE_CUSTOM_SPACE_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CustomSpaceBase::destroy(this as *mut CustomSpaceBase); }

    #[inline]
    pub unsafe fn get_custom_space_index(this: *const Self) -> CustomSpaceIndex {
        CustomSpaceIndex::new(NotCompactableCustomSpace::SPACE_INDEX)
    }

    #[inline]
    pub unsafe fn is_compactable(this: *const Self) -> bool { NotCompactableCustomSpace::SUPPORTS_COMPACTION }
}

/// *
/// Compaction is only supported on spaces that manually manage slots
/// recording.
pub const SUPPORTS_COMPACTION: bool = false;

/// *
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
    rt::VTable<CustomSpace_2<compactor_unittest::CompactableCustomSpace>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CustomSpace_2::<compactor_unittest::CompactableCustomSpace> {
        destroy: CustomSpace::<compactor_unittest::CompactableCustomSpace>::destroy,
        delete: |p0| unsafe {
            CustomSpace::<compactor_unittest::CompactableCustomSpace>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        get_custom_space_index: CustomSpace::<compactor_unittest::CompactableCustomSpace>::get_custom_space_index,
        is_compactable: CustomSpace::<compactor_unittest::CompactableCustomSpace>::is_compactable,
        _of: std::marker::PhantomData,
    },
},));

pub static CUSTOM_SPACE_COMPACTABLE_CUSTOM_SPACE_2_VTABLE: rt::Const<(
    rt::VTable<CustomSpace_2<unified_heap_snapshot_unittest::CompactableCustomSpace>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CustomSpace_2::<unified_heap_snapshot_unittest::CompactableCustomSpace> {
        destroy: CustomSpace::<unified_heap_snapshot_unittest::CompactableCustomSpace>::destroy,
        delete: |p0| unsafe {
            CustomSpace::<unified_heap_snapshot_unittest::CompactableCustomSpace>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        get_custom_space_index:
            CustomSpace::<unified_heap_snapshot_unittest::CompactableCustomSpace>::get_custom_space_index,
        is_compactable: CustomSpace::<unified_heap_snapshot_unittest::CompactableCustomSpace>::is_compactable,
        _of: std::marker::PhantomData,
    },
},));

pub static CUSTOM_SPACE_COMPACTABLE_CUSTOM_SPACE_VTABLE: rt::Const<(
    rt::VTable<CustomSpace_2<CompactableCustomSpace>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CustomSpace_2::<CompactableCustomSpace> {
        destroy: CustomSpace::<CompactableCustomSpace>::destroy,
        delete: |p0| unsafe {
            CustomSpace::<CompactableCustomSpace>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        get_custom_space_index: CustomSpace::<CompactableCustomSpace>::get_custom_space_index,
        is_compactable: CustomSpace::<CompactableCustomSpace>::is_compactable,
        _of: std::marker::PhantomData,
    },
},));

pub static CUSTOM_SPACE_COMPACTABLE_CUSTOM_SPACE_FOR_SAMPLER_VTABLE: rt::Const<(
    rt::VTable<CustomSpace_2<CompactableCustomSpaceForSampler>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CustomSpace_2::<CompactableCustomSpaceForSampler> {
        destroy: CustomSpace::<CompactableCustomSpaceForSampler>::destroy,
        delete: |p0| unsafe {
            CustomSpace::<CompactableCustomSpaceForSampler>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        get_custom_space_index: CustomSpace::<CompactableCustomSpaceForSampler>::get_custom_space_index,
        is_compactable: CustomSpace::<CompactableCustomSpaceForSampler>::is_compactable,
        _of: std::marker::PhantomData,
    },
},));

pub static CUSTOM_SPACE_CUSTOM_SPACE1_VTABLE: rt::Const<(rt::VTable<CustomSpace_2<CustomSpace1>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CustomSpace_2::<CustomSpace1> {
            destroy: CustomSpace::<CustomSpace1>::destroy,
            delete: |p0| unsafe {
                CustomSpace::<CustomSpace1>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            get_custom_space_index: CustomSpace::<CustomSpace1>::get_custom_space_index,
            is_compactable: CustomSpace::<CustomSpace1>::is_compactable,
            _of: std::marker::PhantomData,
        },
    },));

pub static CUSTOM_SPACE_CUSTOM_SPACE2_VTABLE: rt::Const<(rt::VTable<CustomSpace_2<CustomSpace2>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CustomSpace_2::<CustomSpace2> {
            destroy: CustomSpace::<CustomSpace2>::destroy,
            delete: |p0| unsafe {
                CustomSpace::<CustomSpace2>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            get_custom_space_index: CustomSpace::<CustomSpace2>::get_custom_space_index,
            is_compactable: CustomSpace::<CustomSpace2>::is_compactable,
            _of: std::marker::PhantomData,
        },
    },));

pub static CUSTOM_SPACE_CUSTOM_SPACE_FOR_TEST_VTABLE: rt::Const<(rt::VTable<CustomSpace_2<CustomSpaceForTest>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CustomSpace_2::<CustomSpaceForTest> {
            destroy: CustomSpace::<CustomSpaceForTest>::destroy,
            delete: |p0| unsafe {
                CustomSpace::<CustomSpaceForTest>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            get_custom_space_index: CustomSpace::<CustomSpaceForTest>::get_custom_space_index,
            is_compactable: CustomSpace::<CustomSpaceForTest>::is_compactable,
            _of: std::marker::PhantomData,
        },
    },));

pub static CUSTOM_SPACE_DEFAULT_COMPACTABLE_CUSTOM_SPACE_VTABLE: rt::Const<(
    rt::VTable<CustomSpace_2<DefaultCompactableCustomSpace>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CustomSpace_2::<DefaultCompactableCustomSpace> {
        destroy: CustomSpace::<DefaultCompactableCustomSpace>::destroy,
        delete: |p0| unsafe {
            CustomSpace::<DefaultCompactableCustomSpace>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        get_custom_space_index: CustomSpace::<DefaultCompactableCustomSpace>::get_custom_space_index,
        is_compactable: CustomSpace::<DefaultCompactableCustomSpace>::is_compactable,
        _of: std::marker::PhantomData,
    },
},));

pub static CUSTOM_SPACE_NOT_COMPACTABLE_CUSTOM_SPACE_VTABLE: rt::Const<(
    rt::VTable<CustomSpace_2<NotCompactableCustomSpace>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CustomSpace_2::<NotCompactableCustomSpace> {
        destroy: CustomSpace::<NotCompactableCustomSpace>::destroy,
        delete: |p0| unsafe {
            CustomSpace::<NotCompactableCustomSpace>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        get_custom_space_index: CustomSpace::<NotCompactableCustomSpace>::get_custom_space_index,
        is_compactable: CustomSpace::<NotCompactableCustomSpace>::is_compactable,
        _of: std::marker::PhantomData,
    },
},));
