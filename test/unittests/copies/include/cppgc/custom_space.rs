// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/custom-space.h

use crate::include::cppgc::custom_space::{CustomSpaceBase, CustomSpaceIndex};
use crate::test_::unittests::heap::cppgc::allocation_unittest::CompactableCustomSpaceForSampler;
use crate::test_::unittests::heap::cppgc::custom_spaces_unittest::{
    CompactableCustomSpace, CustomSpace1, CustomSpace2, DefaultCompactableCustomSpace, NotCompactableCustomSpace,
};
use crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::CustomSpaceForTest;

// *
// Base class custom spaces should directly inherit from. The class inheriting
// from `CustomSpace` must define `kSpaceIndex` as unique space index. These
// indices need for form a sequence starting at 0.
//
// Example:
// \code
// class CustomSpace1 : public CustomSpace<CustomSpace1> {
// public:
//  static constexpr CustomSpaceIndex kSpaceIndex = 0;
// };
// class CustomSpace2 : public CustomSpace<CustomSpace2> {
// public:
//  static constexpr CustomSpaceIndex kSpaceIndex = 1;
// };
// \endcode
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_CustomSpace_CompactableCustomSpace_7b7e3 {
    pub base: CustomSpaceBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_CustomSpace_CompactableCustomSpace_31522 {
    pub base: CustomSpaceBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_CustomSpace_CompactableCustomSpace_af143 {
    pub base: CustomSpaceBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_CustomSpace_CompactableCustomSpace_vtable_64f60 {
    pub destroy: unsafe fn(*mut cppgc_CustomSpace_CompactableCustomSpace_7b7e3),
    pub delete: unsafe fn(*mut cppgc_CustomSpace_CompactableCustomSpace_7b7e3),
    pub GetCustomSpaceIndex: unsafe fn(*const cppgc_CustomSpace_CompactableCustomSpace_7b7e3) -> CustomSpaceIndex,
    pub IsCompactable: unsafe fn(*const cppgc_CustomSpace_CompactableCustomSpace_7b7e3) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_CustomSpace_CompactableCustomSpace_vtable_c662b {
    pub destroy: unsafe fn(*mut cppgc_CustomSpace_CompactableCustomSpace_31522),
    pub delete: unsafe fn(*mut cppgc_CustomSpace_CompactableCustomSpace_31522),
    pub GetCustomSpaceIndex: unsafe fn(*const cppgc_CustomSpace_CompactableCustomSpace_31522) -> CustomSpaceIndex,
    pub IsCompactable: unsafe fn(*const cppgc_CustomSpace_CompactableCustomSpace_31522) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_CustomSpace_CompactableCustomSpace_vtable_30d0d {
    pub destroy: unsafe fn(*mut cppgc_CustomSpace_CompactableCustomSpace_af143),
    pub delete: unsafe fn(*mut cppgc_CustomSpace_CompactableCustomSpace_af143),
    pub GetCustomSpaceIndex: unsafe fn(*const cppgc_CustomSpace_CompactableCustomSpace_af143) -> CustomSpaceIndex,
    pub IsCompactable: unsafe fn(*const cppgc_CustomSpace_CompactableCustomSpace_af143) -> bool,
}

pub static cppgc_CustomSpace_CompactableCustomSpace_VTABLE_96197: rt::Const<(
    rt::VTable<cppgc_CustomSpace_CompactableCustomSpace_vtable_c662b>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: cppgc_CustomSpace_CompactableCustomSpace_vtable_c662b {
        destroy: cppgc_CustomSpace_CompactableCustomSpace_31522::dtor,
        delete: |p0| unsafe {
            cppgc_CustomSpace_CompactableCustomSpace_31522::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        GetCustomSpaceIndex: cppgc_CustomSpace_CompactableCustomSpace_31522::GetCustomSpaceIndex,
        IsCompactable: cppgc_CustomSpace_CompactableCustomSpace_31522::IsCompactable,
    },
},));

pub static cppgc_CustomSpace_CompactableCustomSpace_VTABLE_6a5cd: rt::Const<(
    rt::VTable<cppgc_CustomSpace_CompactableCustomSpace_vtable_30d0d>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: cppgc_CustomSpace_CompactableCustomSpace_vtable_30d0d {
        destroy: cppgc_CustomSpace_CompactableCustomSpace_af143::dtor,
        delete: |p0| unsafe {
            cppgc_CustomSpace_CompactableCustomSpace_af143::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        GetCustomSpaceIndex: cppgc_CustomSpace_CompactableCustomSpace_af143::GetCustomSpaceIndex,
        IsCompactable: cppgc_CustomSpace_CompactableCustomSpace_af143::IsCompactable,
    },
},));

pub static cppgc_CustomSpace_CompactableCustomSpace_VTABLE_48e5c: rt::Const<(
    rt::VTable<cppgc_CustomSpace_CompactableCustomSpace_vtable_64f60>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: cppgc_CustomSpace_CompactableCustomSpace_vtable_64f60 {
        destroy: cppgc_CustomSpace_CompactableCustomSpace_7b7e3::dtor,
        delete: |p0| unsafe {
            cppgc_CustomSpace_CompactableCustomSpace_7b7e3::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        GetCustomSpaceIndex: cppgc_CustomSpace_CompactableCustomSpace_7b7e3::GetCustomSpaceIndex,
        IsCompactable: cppgc_CustomSpace_CompactableCustomSpace_7b7e3::IsCompactable,
    },
},));

impl cppgc_CustomSpace_CompactableCustomSpace_7b7e3 {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: CustomSpaceBase::new() };
        this.base.vptr = &raw const cppgc_CustomSpace_CompactableCustomSpace_VTABLE_48e5c.0.0.slots as *const rt::Table;
        this
    }
}

impl cppgc_CustomSpace_CompactableCustomSpace_31522 {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: CustomSpaceBase::new() };
        this.base.vptr = &raw const cppgc_CustomSpace_CompactableCustomSpace_VTABLE_96197.0.0.slots as *const rt::Table;
        this
    }
}

impl cppgc_CustomSpace_CompactableCustomSpace_af143 {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: CustomSpaceBase::new() };
        this.base.vptr = &raw const cppgc_CustomSpace_CompactableCustomSpace_VTABLE_6a5cd.0.0.slots as *const rt::Table;
        this
    }
}

impl cppgc_CustomSpace_CompactableCustomSpace_7b7e3 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CustomSpaceBase::dtor(this as *mut CustomSpaceBase); }
}

impl cppgc_CustomSpace_CompactableCustomSpace_31522 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CustomSpaceBase::dtor(this as *mut CustomSpaceBase); }
}

impl cppgc_CustomSpace_CompactableCustomSpace_af143 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CustomSpaceBase::dtor(this as *mut CustomSpaceBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomSpace_CompactableCustomSpaceForSampler {
    pub base: CustomSpaceBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomSpace_CompactableCustomSpaceForSampler_vtable {
    pub destroy: unsafe fn(*mut CustomSpace_CompactableCustomSpaceForSampler),
    pub delete: unsafe fn(*mut CustomSpace_CompactableCustomSpaceForSampler),
    pub GetCustomSpaceIndex: unsafe fn(*const CustomSpace_CompactableCustomSpaceForSampler) -> CustomSpaceIndex,
    pub IsCompactable: unsafe fn(*const CustomSpace_CompactableCustomSpaceForSampler) -> bool,
}

pub static CustomSpace_CompactableCustomSpaceForSampler_VTABLE: rt::Const<(
    rt::VTable<CustomSpace_CompactableCustomSpaceForSampler_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CustomSpace_CompactableCustomSpaceForSampler_vtable {
        destroy: CustomSpace_CompactableCustomSpaceForSampler::dtor,
        delete: |p0| unsafe {
            CustomSpace_CompactableCustomSpaceForSampler::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        GetCustomSpaceIndex: CustomSpace_CompactableCustomSpaceForSampler::GetCustomSpaceIndex,
        IsCompactable: CustomSpace_CompactableCustomSpaceForSampler::IsCompactable,
    },
},));

impl CustomSpace_CompactableCustomSpaceForSampler {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: CustomSpaceBase::new() };
        this.base.vptr = &raw const CustomSpace_CompactableCustomSpaceForSampler_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CustomSpaceBase::dtor(this as *mut CustomSpaceBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomSpace_CustomSpace1 {
    pub base: CustomSpaceBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomSpace_CustomSpace1_vtable {
    pub destroy: unsafe fn(*mut CustomSpace_CustomSpace1),
    pub delete: unsafe fn(*mut CustomSpace_CustomSpace1),
    pub GetCustomSpaceIndex: unsafe fn(*const CustomSpace_CustomSpace1) -> CustomSpaceIndex,
    pub IsCompactable: unsafe fn(*const CustomSpace_CustomSpace1) -> bool,
}

pub static CustomSpace_CustomSpace1_VTABLE: rt::Const<(rt::VTable<CustomSpace_CustomSpace1_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CustomSpace_CustomSpace1_vtable {
            destroy: CustomSpace_CustomSpace1::dtor,
            delete: |p0| unsafe {
                CustomSpace_CustomSpace1::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            GetCustomSpaceIndex: CustomSpace_CustomSpace1::GetCustomSpaceIndex,
            IsCompactable: CustomSpace_CustomSpace1::IsCompactable,
        },
    },));

impl CustomSpace_CustomSpace1 {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: CustomSpaceBase::new() };
        this.base.vptr = &raw const CustomSpace_CustomSpace1_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CustomSpaceBase::dtor(this as *mut CustomSpaceBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomSpace_CustomSpace2 {
    pub base: CustomSpaceBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomSpace_CustomSpace2_vtable {
    pub destroy: unsafe fn(*mut CustomSpace_CustomSpace2),
    pub delete: unsafe fn(*mut CustomSpace_CustomSpace2),
    pub GetCustomSpaceIndex: unsafe fn(*const CustomSpace_CustomSpace2) -> CustomSpaceIndex,
    pub IsCompactable: unsafe fn(*const CustomSpace_CustomSpace2) -> bool,
}

pub static CustomSpace_CustomSpace2_VTABLE: rt::Const<(rt::VTable<CustomSpace_CustomSpace2_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CustomSpace_CustomSpace2_vtable {
            destroy: CustomSpace_CustomSpace2::dtor,
            delete: |p0| unsafe {
                CustomSpace_CustomSpace2::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            GetCustomSpaceIndex: CustomSpace_CustomSpace2::GetCustomSpaceIndex,
            IsCompactable: CustomSpace_CustomSpace2::IsCompactable,
        },
    },));

impl CustomSpace_CustomSpace2 {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: CustomSpaceBase::new() };
        this.base.vptr = &raw const CustomSpace_CustomSpace2_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CustomSpaceBase::dtor(this as *mut CustomSpaceBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomSpace_CustomSpaceForTest {
    pub base: CustomSpaceBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomSpace_CustomSpaceForTest_vtable {
    pub destroy: unsafe fn(*mut CustomSpace_CustomSpaceForTest),
    pub delete: unsafe fn(*mut CustomSpace_CustomSpaceForTest),
    pub GetCustomSpaceIndex: unsafe fn(*const CustomSpace_CustomSpaceForTest) -> CustomSpaceIndex,
    pub IsCompactable: unsafe fn(*const CustomSpace_CustomSpaceForTest) -> bool,
}

pub static CustomSpace_CustomSpaceForTest_VTABLE: rt::Const<(rt::VTable<CustomSpace_CustomSpaceForTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CustomSpace_CustomSpaceForTest_vtable {
            destroy: CustomSpace_CustomSpaceForTest::dtor,
            delete: |p0| unsafe {
                CustomSpace_CustomSpaceForTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            GetCustomSpaceIndex: CustomSpace_CustomSpaceForTest::GetCustomSpaceIndex,
            IsCompactable: CustomSpace_CustomSpaceForTest::IsCompactable,
        },
    },));

impl CustomSpace_CustomSpaceForTest {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: CustomSpaceBase::new() };
        this.base.vptr = &raw const CustomSpace_CustomSpaceForTest_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CustomSpaceBase::dtor(this as *mut CustomSpaceBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomSpace_DefaultCompactableCustomSpace {
    pub base: CustomSpaceBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomSpace_DefaultCompactableCustomSpace_vtable {
    pub destroy: unsafe fn(*mut CustomSpace_DefaultCompactableCustomSpace),
    pub delete: unsafe fn(*mut CustomSpace_DefaultCompactableCustomSpace),
    pub GetCustomSpaceIndex: unsafe fn(*const CustomSpace_DefaultCompactableCustomSpace) -> CustomSpaceIndex,
    pub IsCompactable: unsafe fn(*const CustomSpace_DefaultCompactableCustomSpace) -> bool,
}

pub static CustomSpace_DefaultCompactableCustomSpace_VTABLE: rt::Const<(
    rt::VTable<CustomSpace_DefaultCompactableCustomSpace_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CustomSpace_DefaultCompactableCustomSpace_vtable {
        destroy: CustomSpace_DefaultCompactableCustomSpace::dtor,
        delete: |p0| unsafe {
            CustomSpace_DefaultCompactableCustomSpace::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        GetCustomSpaceIndex: CustomSpace_DefaultCompactableCustomSpace::GetCustomSpaceIndex,
        IsCompactable: CustomSpace_DefaultCompactableCustomSpace::IsCompactable,
    },
},));

impl CustomSpace_DefaultCompactableCustomSpace {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: CustomSpaceBase::new() };
        this.base.vptr = &raw const CustomSpace_DefaultCompactableCustomSpace_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CustomSpaceBase::dtor(this as *mut CustomSpaceBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomSpace_NotCompactableCustomSpace {
    pub base: CustomSpaceBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomSpace_NotCompactableCustomSpace_vtable {
    pub destroy: unsafe fn(*mut CustomSpace_NotCompactableCustomSpace),
    pub delete: unsafe fn(*mut CustomSpace_NotCompactableCustomSpace),
    pub GetCustomSpaceIndex: unsafe fn(*const CustomSpace_NotCompactableCustomSpace) -> CustomSpaceIndex,
    pub IsCompactable: unsafe fn(*const CustomSpace_NotCompactableCustomSpace) -> bool,
}

pub static CustomSpace_NotCompactableCustomSpace_VTABLE: rt::Const<(
    rt::VTable<CustomSpace_NotCompactableCustomSpace_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CustomSpace_NotCompactableCustomSpace_vtable {
        destroy: CustomSpace_NotCompactableCustomSpace::dtor,
        delete: |p0| unsafe {
            CustomSpace_NotCompactableCustomSpace::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        GetCustomSpaceIndex: CustomSpace_NotCompactableCustomSpace::GetCustomSpaceIndex,
        IsCompactable: CustomSpace_NotCompactableCustomSpace::IsCompactable,
    },
},));

impl CustomSpace_NotCompactableCustomSpace {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: CustomSpaceBase::new() };
        this.base.vptr = &raw const CustomSpace_NotCompactableCustomSpace_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CustomSpaceBase::dtor(this as *mut CustomSpaceBase); }
}

impl CustomSpace_CustomSpace1 {
    // *
    // Compaction is only supported on spaces that manually manage slots
    // recording.
    pub const kSupportsCompaction: bool = false;
}

impl CustomSpace_CustomSpace2 {
    pub const kSupportsCompaction: bool = false;
}

impl CustomSpace_CustomSpaceForTest {
    pub const kSupportsCompaction: bool = false;
}

impl CustomSpace_DefaultCompactableCustomSpace {
    pub const kSupportsCompaction: bool = false;
}

impl cppgc_CustomSpace_CompactableCustomSpace_7b7e3 {
    #[inline]
    pub unsafe fn GetCustomSpaceIndex(this: *const Self) -> CustomSpaceIndex {
        CustomSpaceIndex::new(CompactableCustomSpace::kSpaceIndex)
    }
}

impl cppgc_CustomSpace_CompactableCustomSpace_31522 {
    #[inline]
    pub unsafe fn GetCustomSpaceIndex(this: *const Self) -> CustomSpaceIndex {
        CustomSpaceIndex::new(
            crate::test_::unittests::heap::cppgc::compactor_unittest::CompactableCustomSpace::kSpaceIndex,
        )
    }
}

impl cppgc_CustomSpace_CompactableCustomSpace_af143 {
    #[inline]
    pub unsafe fn GetCustomSpaceIndex(this: *const Self) -> CustomSpaceIndex {
        CustomSpaceIndex::new(crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::CompactableCustomSpace::kSpaceIndex)
    }
}

impl CustomSpace_CompactableCustomSpaceForSampler {
    #[inline]
    pub unsafe fn GetCustomSpaceIndex(this: *const Self) -> CustomSpaceIndex {
        CompactableCustomSpaceForSampler::kSpaceIndex
    }
}

impl CustomSpace_CustomSpace1 {
    #[inline]
    pub unsafe fn GetCustomSpaceIndex(this: *const Self) -> CustomSpaceIndex {
        CustomSpaceIndex::new(CustomSpace1::kSpaceIndex)
    }
}

impl CustomSpace_CustomSpace2 {
    #[inline]
    pub unsafe fn GetCustomSpaceIndex(this: *const Self) -> CustomSpaceIndex {
        CustomSpaceIndex::new(CustomSpace2::kSpaceIndex)
    }
}

impl CustomSpace_CustomSpaceForTest {
    #[inline]
    pub unsafe fn GetCustomSpaceIndex(this: *const Self) -> CustomSpaceIndex {
        CustomSpaceIndex::new(CustomSpaceForTest::kSpaceIndex)
    }
}

impl CustomSpace_DefaultCompactableCustomSpace {
    #[inline]
    pub unsafe fn GetCustomSpaceIndex(this: *const Self) -> CustomSpaceIndex {
        CustomSpaceIndex::new(DefaultCompactableCustomSpace::kSpaceIndex)
    }
}

impl CustomSpace_NotCompactableCustomSpace {
    #[inline]
    pub unsafe fn GetCustomSpaceIndex(this: *const Self) -> CustomSpaceIndex {
        CustomSpaceIndex::new(NotCompactableCustomSpace::kSpaceIndex)
    }
}

impl cppgc_CustomSpace_CompactableCustomSpace_7b7e3 {
    #[inline]
    pub unsafe fn IsCompactable(this: *const Self) -> bool { CompactableCustomSpace::kSupportsCompaction }
}

impl cppgc_CustomSpace_CompactableCustomSpace_31522 {
    #[inline]
    pub unsafe fn IsCompactable(this: *const Self) -> bool {
        crate::test_::unittests::heap::cppgc::compactor_unittest::CompactableCustomSpace::kSupportsCompaction
    }
}

impl cppgc_CustomSpace_CompactableCustomSpace_af143 {
    #[inline]
    pub unsafe fn IsCompactable(this: *const Self) -> bool {
        crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::CompactableCustomSpace::kSupportsCompaction
    }
}

impl CustomSpace_CompactableCustomSpaceForSampler {
    #[inline]
    pub unsafe fn IsCompactable(this: *const Self) -> bool { CompactableCustomSpaceForSampler::kSupportsCompaction }
}

impl CustomSpace_CustomSpace1 {
    #[inline]
    pub unsafe fn IsCompactable(this: *const Self) -> bool { Self::kSupportsCompaction }
}

impl CustomSpace_CustomSpace2 {
    #[inline]
    pub unsafe fn IsCompactable(this: *const Self) -> bool { Self::kSupportsCompaction }
}

impl CustomSpace_CustomSpaceForTest {
    #[inline]
    pub unsafe fn IsCompactable(this: *const Self) -> bool { Self::kSupportsCompaction }
}

impl CustomSpace_DefaultCompactableCustomSpace {
    #[inline]
    pub unsafe fn IsCompactable(this: *const Self) -> bool { Self::kSupportsCompaction }
}

impl CustomSpace_NotCompactableCustomSpace {
    #[inline]
    pub unsafe fn IsCompactable(this: *const Self) -> bool { NotCompactableCustomSpace::kSupportsCompaction }
}
