// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/custom-space.h

use crate::include::cppgc::custom_space::{CustomSpace, CustomSpaceBase, CustomSpaceIndex, CustomSpace_vtable};
use crate::test_::unittests::heap::cppgc::allocation_unittest::CompactableCustomSpaceForSampler;
use crate::test_::unittests::heap::cppgc::compactor_unittest::CompactableCustomSpace;
use crate::test_::unittests::heap::cppgc::custom_spaces_unittest::{
    CustomSpace1, CustomSpace2, DefaultCompactableCustomSpace, NotCompactableCustomSpace,
};
use crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::CustomSpaceForTest;

/// *
/// Base class custom spaces should directly inherit from. The class inheriting
/// from `CustomSpace` must define `kSpaceIndex` as unique space index. These
/// indices need for form a sequence starting at 0.
///
/// Example:
/// \code
/// class CustomSpace1 : public CustomSpace<CustomSpace1> {
/// public:
///  static constexpr CustomSpaceIndex kSpaceIndex = 0;
/// };
/// class CustomSpace2 : public CustomSpace<CustomSpace2> {
/// public:
///  static constexpr CustomSpaceIndex kSpaceIndex = 1;
/// };
/// \endcode
pub static cppgc_CustomSpace_CompactableCustomSpace_VTABLE_96197: rt::Const<(
    rt::VTable<CustomSpace_vtable<CompactableCustomSpace>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CustomSpace_vtable::<CompactableCustomSpace> {
        destroy: CustomSpace::<CompactableCustomSpace>::cppgc_dtor_ed9f3,
        delete: |p0| unsafe {
            CustomSpace::<CompactableCustomSpace>::cppgc_dtor_ed9f3(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        GetCustomSpaceIndex: CustomSpace::<CompactableCustomSpace>::cppgc_GetCustomSpaceIndex_const_8b296,
        IsCompactable: CustomSpace::<CompactableCustomSpace>::cppgc_IsCompactable_const_4ebae,
        _of: std::marker::PhantomData,
    },
},));

pub static cppgc_CustomSpace_CompactableCustomSpace_VTABLE_6a5cd: rt::Const<(
    rt::VTable<
        CustomSpace_vtable<
            crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::CompactableCustomSpace,
        >,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CustomSpace_vtable::<
        crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::CompactableCustomSpace,
    > {
        destroy: CustomSpace::<
            crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::CompactableCustomSpace,
        >::cppgc_dtor_87f4d,
        delete: |p0| unsafe {
            CustomSpace::<
                crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::CompactableCustomSpace,
            >::cppgc_dtor_87f4d(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        GetCustomSpaceIndex: CustomSpace::<
            crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::CompactableCustomSpace,
        >::cppgc_GetCustomSpaceIndex_const_b0951,
        IsCompactable: CustomSpace::<
            crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::CompactableCustomSpace,
        >::cppgc_IsCompactable_const_e3d63,
        _of: std::marker::PhantomData,
    },
},));

pub static cppgc_CustomSpace_CompactableCustomSpace_VTABLE_48e5c: rt::Const<(
    rt::VTable<
        CustomSpace_vtable<crate::test_::unittests::heap::cppgc::custom_spaces_unittest::CompactableCustomSpace>,
    >,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots:
            CustomSpace_vtable::<crate::test_::unittests::heap::cppgc::custom_spaces_unittest::CompactableCustomSpace> {
                destroy: CustomSpace::<
                    crate::test_::unittests::heap::cppgc::custom_spaces_unittest::CompactableCustomSpace,
                >::cppgc_dtor_178ad,
                delete: |p0| unsafe {
                    CustomSpace::<crate::test_::unittests::heap::cppgc::custom_spaces_unittest::CompactableCustomSpace>::cppgc_dtor_178ad(p0);
                    rt::operator_delete(p0 as *mut rt::c_void);
                },
                GetCustomSpaceIndex: CustomSpace::<
                    crate::test_::unittests::heap::cppgc::custom_spaces_unittest::CompactableCustomSpace,
                >::cppgc_GetCustomSpaceIndex_const_3e70b,
                IsCompactable: CustomSpace::<
                    crate::test_::unittests::heap::cppgc::custom_spaces_unittest::CompactableCustomSpace,
                >::cppgc_IsCompactable_const_30a8e,
                _of: std::marker::PhantomData,
            },
    },
));

impl CustomSpace<crate::test_::unittests::heap::cppgc::custom_spaces_unittest::CompactableCustomSpace> {
    #[inline]
    pub unsafe fn cppgc_new_4e42c() -> Self {
        let mut this = Self { base: CustomSpaceBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const cppgc_CustomSpace_CompactableCustomSpace_VTABLE_48e5c.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn cppgc_dtor_178ad(this: *mut Self) { CustomSpaceBase::dtor(this as *mut CustomSpaceBase); }

    #[inline]
    pub unsafe fn cppgc_GetCustomSpaceIndex_const_3e70b(this: *const Self) -> CustomSpaceIndex {
        CustomSpaceIndex::new(
            crate::test_::unittests::heap::cppgc::custom_spaces_unittest::CompactableCustomSpace::kSpaceIndex,
        )
    }

    #[inline]
    pub unsafe fn cppgc_IsCompactable_const_30a8e(this: *const Self) -> bool {
        crate::test_::unittests::heap::cppgc::custom_spaces_unittest::CompactableCustomSpace::kSupportsCompaction
    }
}

impl CustomSpace<CompactableCustomSpace> {
    #[inline]
    pub unsafe fn cppgc_new_aacb9() -> Self {
        let mut this = Self { base: CustomSpaceBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const cppgc_CustomSpace_CompactableCustomSpace_VTABLE_96197.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn cppgc_dtor_ed9f3(this: *mut Self) { CustomSpaceBase::dtor(this as *mut CustomSpaceBase); }

    #[inline]
    pub unsafe fn cppgc_GetCustomSpaceIndex_const_8b296(this: *const Self) -> CustomSpaceIndex {
        CustomSpaceIndex::new(CompactableCustomSpace::kSpaceIndex)
    }

    #[inline]
    pub unsafe fn cppgc_IsCompactable_const_4ebae(this: *const Self) -> bool {
        CompactableCustomSpace::kSupportsCompaction
    }
}

impl CustomSpace<crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::CompactableCustomSpace> {
    #[inline]
    pub unsafe fn cppgc_new_9973e() -> Self {
        let mut this = Self { base: CustomSpaceBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const cppgc_CustomSpace_CompactableCustomSpace_VTABLE_6a5cd.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn cppgc_dtor_87f4d(this: *mut Self) { CustomSpaceBase::dtor(this as *mut CustomSpaceBase); }

    #[inline]
    pub unsafe fn cppgc_GetCustomSpaceIndex_const_b0951(this: *const Self) -> CustomSpaceIndex {
        CustomSpaceIndex::new(crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::CompactableCustomSpace::kSpaceIndex)
    }

    #[inline]
    pub unsafe fn cppgc_IsCompactable_const_e3d63(this: *const Self) -> bool {
        crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::CompactableCustomSpace::kSupportsCompaction
    }
}

pub static CustomSpace_CompactableCustomSpaceForSampler_VTABLE: rt::Const<(
    rt::VTable<CustomSpace_vtable<CompactableCustomSpaceForSampler>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CustomSpace_vtable::<CompactableCustomSpaceForSampler> {
        destroy: CustomSpace::<CompactableCustomSpaceForSampler>::cppgc_dtor_d1347,
        delete: |p0| unsafe {
            CustomSpace::<CompactableCustomSpaceForSampler>::cppgc_dtor_d1347(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        GetCustomSpaceIndex: CustomSpace::<CompactableCustomSpaceForSampler>::cppgc_GetCustomSpaceIndex_const_127ae,
        IsCompactable: CustomSpace::<CompactableCustomSpaceForSampler>::cppgc_IsCompactable_const_fb906,
        _of: std::marker::PhantomData,
    },
},));

impl CustomSpace<CompactableCustomSpaceForSampler> {
    #[inline]
    pub unsafe fn cppgc_new_5cbda() -> Self {
        let mut this = Self { base: CustomSpaceBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const CustomSpace_CompactableCustomSpaceForSampler_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn cppgc_dtor_d1347(this: *mut Self) { CustomSpaceBase::dtor(this as *mut CustomSpaceBase); }

    #[inline]
    pub unsafe fn cppgc_GetCustomSpaceIndex_const_127ae(this: *const Self) -> CustomSpaceIndex {
        CompactableCustomSpaceForSampler::kSpaceIndex
    }

    #[inline]
    pub unsafe fn cppgc_IsCompactable_const_fb906(this: *const Self) -> bool {
        CompactableCustomSpaceForSampler::kSupportsCompaction
    }
}

pub static CustomSpace_CustomSpace1_VTABLE: rt::Const<(rt::VTable<CustomSpace_vtable<CustomSpace1>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CustomSpace_vtable::<CustomSpace1> {
            destroy: CustomSpace::<CustomSpace1>::cppgc_dtor_02f35,
            delete: |p0| unsafe {
                CustomSpace::<CustomSpace1>::cppgc_dtor_02f35(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            GetCustomSpaceIndex: CustomSpace::<CustomSpace1>::cppgc_GetCustomSpaceIndex_const_0724a,
            IsCompactable: CustomSpace::<CustomSpace1>::cppgc_IsCompactable_const_6dcf6,
            _of: std::marker::PhantomData,
        },
    },));

impl CustomSpace<CustomSpace1> {
    #[inline]
    pub unsafe fn cppgc_new_5e23a() -> Self {
        let mut this = Self { base: CustomSpaceBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const CustomSpace_CustomSpace1_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn cppgc_dtor_02f35(this: *mut Self) { CustomSpaceBase::dtor(this as *mut CustomSpaceBase); }

    #[inline]
    pub unsafe fn cppgc_GetCustomSpaceIndex_const_0724a(this: *const Self) -> CustomSpaceIndex {
        CustomSpaceIndex::new(CustomSpace1::kSpaceIndex)
    }

    #[inline]
    pub unsafe fn cppgc_IsCompactable_const_6dcf6(this: *const Self) -> bool { kSupportsCompaction }
}

pub static CustomSpace_CustomSpace2_VTABLE: rt::Const<(rt::VTable<CustomSpace_vtable<CustomSpace2>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CustomSpace_vtable::<CustomSpace2> {
            destroy: CustomSpace::<CustomSpace2>::cppgc_dtor_284dd,
            delete: |p0| unsafe {
                CustomSpace::<CustomSpace2>::cppgc_dtor_284dd(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            GetCustomSpaceIndex: CustomSpace::<CustomSpace2>::cppgc_GetCustomSpaceIndex_const_5d53f,
            IsCompactable: CustomSpace::<CustomSpace2>::cppgc_IsCompactable_const_4bec6,
            _of: std::marker::PhantomData,
        },
    },));

impl CustomSpace<CustomSpace2> {
    #[inline]
    pub unsafe fn cppgc_new_9fa3f() -> Self {
        let mut this = Self { base: CustomSpaceBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const CustomSpace_CustomSpace2_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn cppgc_dtor_284dd(this: *mut Self) { CustomSpaceBase::dtor(this as *mut CustomSpaceBase); }

    #[inline]
    pub unsafe fn cppgc_GetCustomSpaceIndex_const_5d53f(this: *const Self) -> CustomSpaceIndex {
        CustomSpaceIndex::new(CustomSpace2::kSpaceIndex)
    }

    #[inline]
    pub unsafe fn cppgc_IsCompactable_const_4bec6(this: *const Self) -> bool { kSupportsCompaction }
}

pub static CustomSpace_CustomSpaceForTest_VTABLE: rt::Const<(rt::VTable<CustomSpace_vtable<CustomSpaceForTest>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CustomSpace_vtable::<CustomSpaceForTest> {
            destroy: CustomSpace::<CustomSpaceForTest>::cppgc_dtor_02820,
            delete: |p0| unsafe {
                CustomSpace::<CustomSpaceForTest>::cppgc_dtor_02820(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            GetCustomSpaceIndex: CustomSpace::<CustomSpaceForTest>::cppgc_GetCustomSpaceIndex_const_e5f32,
            IsCompactable: CustomSpace::<CustomSpaceForTest>::cppgc_IsCompactable_const_e2874,
            _of: std::marker::PhantomData,
        },
    },));

impl CustomSpace<CustomSpaceForTest> {
    #[inline]
    pub unsafe fn cppgc_new_11626() -> Self {
        let mut this = Self { base: CustomSpaceBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const CustomSpace_CustomSpaceForTest_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn cppgc_dtor_02820(this: *mut Self) { CustomSpaceBase::dtor(this as *mut CustomSpaceBase); }

    #[inline]
    pub unsafe fn cppgc_GetCustomSpaceIndex_const_e5f32(this: *const Self) -> CustomSpaceIndex {
        CustomSpaceIndex::new(CustomSpaceForTest::kSpaceIndex)
    }

    #[inline]
    pub unsafe fn cppgc_IsCompactable_const_e2874(this: *const Self) -> bool { kSupportsCompaction }
}

pub static CustomSpace_DefaultCompactableCustomSpace_VTABLE: rt::Const<(
    rt::VTable<CustomSpace_vtable<DefaultCompactableCustomSpace>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CustomSpace_vtable::<DefaultCompactableCustomSpace> {
        destroy: CustomSpace::<DefaultCompactableCustomSpace>::cppgc_dtor_73b28,
        delete: |p0| unsafe {
            CustomSpace::<DefaultCompactableCustomSpace>::cppgc_dtor_73b28(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        GetCustomSpaceIndex: CustomSpace::<DefaultCompactableCustomSpace>::cppgc_GetCustomSpaceIndex_const_56f33,
        IsCompactable: CustomSpace::<DefaultCompactableCustomSpace>::cppgc_IsCompactable_const_2ed95,
        _of: std::marker::PhantomData,
    },
},));

impl CustomSpace<DefaultCompactableCustomSpace> {
    #[inline]
    pub unsafe fn cppgc_new_e4b63() -> Self {
        let mut this = Self { base: CustomSpaceBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const CustomSpace_DefaultCompactableCustomSpace_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn cppgc_dtor_73b28(this: *mut Self) { CustomSpaceBase::dtor(this as *mut CustomSpaceBase); }

    #[inline]
    pub unsafe fn cppgc_GetCustomSpaceIndex_const_56f33(this: *const Self) -> CustomSpaceIndex {
        CustomSpaceIndex::new(DefaultCompactableCustomSpace::kSpaceIndex)
    }

    #[inline]
    pub unsafe fn cppgc_IsCompactable_const_2ed95(this: *const Self) -> bool { kSupportsCompaction }
}

pub static CustomSpace_NotCompactableCustomSpace_VTABLE: rt::Const<(
    rt::VTable<CustomSpace_vtable<NotCompactableCustomSpace>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CustomSpace_vtable::<NotCompactableCustomSpace> {
        destroy: CustomSpace::<NotCompactableCustomSpace>::cppgc_dtor_ed349,
        delete: |p0| unsafe {
            CustomSpace::<NotCompactableCustomSpace>::cppgc_dtor_ed349(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        GetCustomSpaceIndex: CustomSpace::<NotCompactableCustomSpace>::cppgc_GetCustomSpaceIndex_const_1e2c5,
        IsCompactable: CustomSpace::<NotCompactableCustomSpace>::cppgc_IsCompactable_const_459c3,
        _of: std::marker::PhantomData,
    },
},));

impl CustomSpace<NotCompactableCustomSpace> {
    #[inline]
    pub unsafe fn cppgc_new_a9f8d() -> Self {
        let mut this = Self { base: CustomSpaceBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const CustomSpace_NotCompactableCustomSpace_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn cppgc_dtor_ed349(this: *mut Self) { CustomSpaceBase::dtor(this as *mut CustomSpaceBase); }

    #[inline]
    pub unsafe fn cppgc_GetCustomSpaceIndex_const_1e2c5(this: *const Self) -> CustomSpaceIndex {
        CustomSpaceIndex::new(NotCompactableCustomSpace::kSpaceIndex)
    }

    #[inline]
    pub unsafe fn cppgc_IsCompactable_const_459c3(this: *const Self) -> bool {
        NotCompactableCustomSpace::kSupportsCompaction
    }
}

/// *
/// Compaction is only supported on spaces that manually manage slots
/// recording.
pub const kSupportsCompaction: bool = false;
