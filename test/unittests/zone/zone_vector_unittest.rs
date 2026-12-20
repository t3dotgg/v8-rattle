// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/zone/zone-vector-unittest.cc

use crate::lib::__functional::operations::__Cr_less_755af;
use crate::lib::__iterator::access::__Cr_end_T_28_6c3bd;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_b539b, __Cr_unique_ptr_d519_ad519, make_unique_T_712, unique_ptr_3734, unique_ptr_6254,
    unique_ptr_8b1d,
};
use crate::lib::__optional::optional::{
    __Cr___optional_destruct_base_85709, optional_ZoneVector_CopyAssignable, optional_ZoneVector_MoveAssignable,
    optional_ZoneVector_NotAssignable, optional_ZoneVector_Trivial,
};
use crate::lib::__tree::{__Cr___tree_16ad7, __Cr___tree_node_c55ed, __Cr_op_ne_T_T_76893, __tree_node_destructor};
use crate::lib::initializer_list::initializer_list;
use crate::lib::set::set;
use crate::lib::string::basic_string;
use crate::src::base::logging::{CmpEQImpl_i32_usize, CmpEQImpl_usize_usize, V8_Fatal, base_CmpEQImpl_T_T_424_52daf};
use crate::src::zone::zone_containers::ZoneVector;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_ZoneVectorTest;
use crate::test_::unittests::test_utils::{WithDefaultPlatformMixin, WithZoneMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveSet<T> {
    pub set_: set<
        *const T,
        __Cr_less_755af<*const T>,
        allocator<*const T>,
        __Cr___tree_16ad7<*const T, __Cr_less_755af<*const T>, allocator<*const T>>,
    >,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> rt::Destroy for LiveSet<T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut LiveSet<T>) { LiveSet::<T>::dtor(this) }
}

impl<T: Copy> LiveSet<T> {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        set::<
            *const T,
            __Cr_less_755af<*const T>,
            allocator<*const T>,
            __Cr___tree_16ad7<*const T, __Cr_less_755af<*const T>, allocator<*const T>>,
        >::ctor(&raw mut (*this).set_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        set::<
            *const T,
            __Cr_less_755af<*const T>,
            allocator<*const T>,
            __Cr___tree_16ad7<*const T, __Cr_less_755af<*const T>, allocator<*const T>>,
        >::__Cr_dtor_573f9(&raw mut (*this).set_);
    }

    #[inline]
    pub unsafe fn Add(this: *mut Self, new_entry: *const T)
    where
        __Cr_unique_ptr_b539b<
            __Cr___tree_node_c55ed<*const T, *const T>,
            __tree_node_destructor<allocator<__Cr___tree_node_c55ed<*const T, *const T>>>,
        >: rt::Destroy,
    {
        rt::check!(!Self::Contains(this, new_entry), V8_Fatal, c"!Contains(new_entry)");
        set::<
            *const T,
            __Cr_less_755af<*const T>,
            allocator<*const T>,
            __Cr___tree_16ad7<*const T, __Cr_less_755af<*const T>, allocator<*const T>>,
        >::__Cr_insert_T_710c3(&raw mut (*this).set_, &raw const new_entry);
    }

    #[inline]
    pub unsafe fn Remove(this: *mut Self, old_entry: *const T) {
        rt::check!(Self::Contains(this, old_entry), V8_Fatal, c"Contains(old_entry)");
        set::<
            *const T,
            __Cr_less_755af<*const T>,
            allocator<*const T>,
            __Cr___tree_16ad7<*const T, __Cr_less_755af<*const T>, allocator<*const T>>,
        >::__Cr_erase_T_49d91(&raw mut (*this).set_, &raw const old_entry);
    }

    #[inline]
    pub unsafe fn CheckContainsAll(this: *mut Self, vector: *mut ZoneVector<T>) {
        let _cmp = CmpEQImpl_usize_usize(
            ZoneVector::<T>::size(vector),
            set::<
                *const T,
                __Cr_less_755af<*const T>,
                allocator<*const T>,
                __Cr___tree_16ad7<*const T, __Cr_less_755af<*const T>, allocator<*const T>>,
            >::__Cr_size_const_35003(&raw const (*this).set_),
        );
        rt::check!(_cmp, V8_Fatal, c"vector.size() == set_.size()");
        let mut m = ZoneVector::<T>::begin(vector) as *const T;
        while m != ZoneVector::<T>::end(vector) as *const T {
            rt::check!(Self::Contains(this, m), V8_Fatal, c"Contains(m)");
            m = m.add(1);
        }
    }

    #[inline]
    pub unsafe fn CheckEmpty(this: *mut Self) {
        let _cmp = CmpEQImpl_i32_usize(
            0,
            set::<
                *const T,
                __Cr_less_755af<*const T>,
                allocator<*const T>,
                __Cr___tree_16ad7<*const T, __Cr_less_755af<*const T>, allocator<*const T>>,
            >::__Cr_size_const_35003(&raw const (*this).set_),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == set_.size()");
    }

    #[inline]
    pub unsafe fn Contains(this: *mut Self, entry: *const T) -> bool {
        // std::set::contains is a C++20 extension.
        __Cr_op_ne_T_T_76893::<*const T, __Cr___tree_node_c55ed<*const T, *const T>>(
            set::<
                *const T,
                __Cr_less_755af<*const T>,
                allocator<*const T>,
                __Cr___tree_16ad7<*const T, __Cr_less_755af<*const T>, allocator<*const T>>,
            >::__Cr_find_T_88119(&raw mut (*this).set_, &raw const entry),
            set::<
                *const T,
                __Cr_less_755af<*const T>,
                allocator<*const T>,
                __Cr___tree_16ad7<*const T, __Cr_less_755af<*const T>, allocator<*const T>>,
            >::__Cr_end_f4c17::<__Cr___tree_node_c55ed<*const T, *const T>>(&raw mut (*this).set_),
        )
    }
}

pub unsafe fn live_set_CopyAssignable() -> *mut LiveSet<CopyAssignable> {
    if live_set_CopyAssignable_static_live_set_guard.begin() {
        LiveSet::<CopyAssignable>::ctor(live_set_CopyAssignable_static_live_set.p());
        rt::at_exit!(live_set_CopyAssignable_static_live_set.p());
        live_set_CopyAssignable_static_live_set_guard.end();
    }
    live_set_CopyAssignable_static_live_set.p()
}

pub unsafe fn live_set_MoveAssignable() -> *mut LiveSet<MoveAssignable> {
    if live_set_MoveAssignable_static_live_set_guard.begin() {
        LiveSet::<MoveAssignable>::ctor(live_set_MoveAssignable_static_live_set.p());
        rt::at_exit!(live_set_MoveAssignable_static_live_set.p());
        live_set_MoveAssignable_static_live_set_guard.end();
    }
    live_set_MoveAssignable_static_live_set.p()
}

pub unsafe fn live_set_NotAssignable() -> *mut LiveSet<NotAssignable> {
    if live_set_NotAssignable_static_live_set_guard.begin() {
        LiveSet::<NotAssignable>::ctor(live_set_NotAssignable_static_live_set.p());
        rt::at_exit!(live_set_NotAssignable_static_live_set.p());
        live_set_NotAssignable_static_live_set_guard.end();
    }
    live_set_NotAssignable_static_live_set.p()
}

pub unsafe fn live_set_Trivial() -> *mut LiveSet_Trivial { live_set_Trivial_static_live_set.p() }

pub static live_set_MoveAssignable_static_live_set: rt::Global<LiveSet<MoveAssignable>> = rt::Global::zeroed();

pub static live_set_Trivial_static_live_set: rt::Global<LiveSet_Trivial> = rt::Global::zeroed();

pub static live_set_NotAssignable_static_live_set: rt::Global<LiveSet<NotAssignable>> = rt::Global::zeroed();

pub static live_set_CopyAssignable_static_live_set: rt::Global<LiveSet<CopyAssignable>> = rt::Global::zeroed();

pub static live_set_MoveAssignable_static_live_set_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static live_set_NotAssignable_static_live_set_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static live_set_CopyAssignable_static_live_set_guard: rt::StaticGuard = rt::StaticGuard::new();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Trivial {
    pub id_: i32,
}

impl Trivial {
    #[inline]
    pub unsafe fn new(id: i32) -> Self { Self { id_: id } }

    #[inline]
    pub unsafe fn id(self) -> i32 { self.id_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveSet_Trivial {
    pub _empty: u8,
}

impl LiveSet_Trivial {
    #[inline]
    pub unsafe fn CheckContainsAll(this: *mut Self, p1: *mut ZoneVector<Trivial>) {}

    #[inline]
    pub unsafe fn CheckEmpty(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyAssignable {
    pub id_: i32,
}

impl rt::Destroy for CopyAssignable {
    #[inline(always)]
    unsafe fn destroy(this: *mut CopyAssignable) { CopyAssignable::dtor(this) }
}

impl CopyAssignable {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, id: i32) {
        (*this).id_ = id;
        LiveSet::<Self>::Add(live_set_CopyAssignable(), this);
    }

    #[inline]
    pub unsafe fn ctor_CopyAssignable_ref(this: *mut Self, other: *const Self) {
        (*this).id_ = (*other).id_;
        LiveSet::<Self>::Add(live_set_CopyAssignable(), this);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LiveSet::<Self>::Remove(live_set_CopyAssignable(), this); }

    #[inline]
    pub unsafe fn id(this: *const Self) -> i32 { (*this).id_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveAssignable {
    pub id_: i32,
}

impl rt::Destroy for MoveAssignable {
    #[inline(always)]
    unsafe fn destroy(this: *mut MoveAssignable) { MoveAssignable::dtor(this) }
}

impl MoveAssignable {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, id: i32) {
        (*this).id_ = id;
        LiveSet::<Self>::Add(live_set_MoveAssignable(), this);
    }

    #[inline]
    pub unsafe fn internal_ctor_MoveAssignable_ref_daaf0(this: *mut Self, other: *const Self) {
        (*this).id_ = (*other).id_;
        LiveSet::<Self>::Add(live_set_MoveAssignable(), this);
    }

    #[inline]
    pub unsafe fn internal_ctor_MoveAssignable_ref_01c58(this: *mut Self, other: *mut Self) {
        (*this).id_ = (*other).id_;
        LiveSet::<Self>::Add(live_set_MoveAssignable(), this);
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *mut Self) -> *mut Self {
        (*this).id_ = (*other).id_;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LiveSet::<Self>::Remove(live_set_MoveAssignable(), this); }

    #[inline]
    pub unsafe fn id(this: *const Self) -> i32 { (*this).id_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NotAssignable {
    pub id_: i32,
}

impl rt::Destroy for NotAssignable {
    #[inline(always)]
    unsafe fn destroy(this: *mut NotAssignable) { NotAssignable::dtor(this) }
}

impl NotAssignable {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, id: i32) {
        (*this).id_ = id;
        LiveSet::<Self>::Add(live_set_NotAssignable(), this);
    }

    #[inline]
    pub unsafe fn ctor_NotAssignable_ref(this: *mut Self, other: *const Self) {
        (*this).id_ = (*other).id_;
        LiveSet::<Self>::Add(live_set_NotAssignable(), this);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LiveSet::<Self>::Remove(live_set_NotAssignable(), this); }

    #[inline]
    pub unsafe fn id(this: *const Self) -> i32 { (*this).id_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneVectorTest {
    pub base: WithZoneMixin<WithDefaultPlatformMixin<Test>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneVectorTest_vtable {
    pub destroy: unsafe fn(*mut ZoneVectorTest),
    pub delete: unsafe fn(*mut ZoneVectorTest),
    pub SetUp: unsafe fn(*mut ZoneVectorTest),
    pub TearDown: unsafe fn(*mut ZoneVectorTest),
    pub TestBody: unsafe fn(*mut ZoneVectorTest),
    pub Setup: unsafe fn(*mut ZoneVectorTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ZoneVectorTest_VTABLE: rt::Const<(rt::VTable<ZoneVectorTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ZoneVectorTest_vtable {
        destroy: ZoneVectorTest::dtor,
        delete: |p0| unsafe {
            ZoneVectorTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ZoneVectorTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixin<Test>>::internal_ctor_8ea3e(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        );
        *(this as *mut *const rt::Table) = &raw const ZoneVectorTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixin<Test>>::internal_dtor_c236d(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        );
    }

    #[inline]
    pub unsafe fn CheckConsistency_CopyAssignable(
        this: *mut Self,
        vector: *mut ZoneVector<CopyAssignable>,
        ids: initializer_list<i32>,
    ) {
        LiveSet::<CopyAssignable>::CheckContainsAll(live_set_CopyAssignable(), vector);
        let _cmp = CmpEQImpl_usize_usize(ZoneVector::<CopyAssignable>::size(vector), ids.size());
        rt::check!(_cmp, V8_Fatal, c"vector.size() == ids.size()");
        let mut it = ids.begin();
        for i in 0..ids.size() {
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                *it,
                CopyAssignable::id(ZoneVector::<CopyAssignable>::op_index(vector, i)),
            );
            it = it.add(1);
            rt::check!(_cmp, V8_Fatal, c"*it++ == vector[i].id()");
        }
    }

    #[inline]
    pub unsafe fn CheckConsistency_MoveAssignable(
        this: *mut Self,
        vector: *mut ZoneVector<MoveAssignable>,
        ids: initializer_list<i32>,
    ) {
        LiveSet::<MoveAssignable>::CheckContainsAll(live_set_MoveAssignable(), vector);
        let _cmp = CmpEQImpl_usize_usize(ZoneVector::<MoveAssignable>::size(vector), ids.size());
        rt::check!(_cmp, V8_Fatal, c"vector.size() == ids.size()");
        let mut it = ids.begin();
        for i in 0..ids.size() {
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                *it,
                MoveAssignable::id(ZoneVector::<MoveAssignable>::op_index(vector, i)),
            );
            it = it.add(1);
            rt::check!(_cmp, V8_Fatal, c"*it++ == vector[i].id()");
        }
    }

    #[inline]
    pub unsafe fn CheckConsistency_NotAssignable(
        this: *mut Self,
        vector: *mut ZoneVector<NotAssignable>,
        ids: initializer_list<i32>,
    ) {
        LiveSet::<NotAssignable>::CheckContainsAll(live_set_NotAssignable(), vector);
        let _cmp = CmpEQImpl_usize_usize(ZoneVector::<NotAssignable>::size(vector), ids.size());
        rt::check!(_cmp, V8_Fatal, c"vector.size() == ids.size()");
        let mut it = ids.begin();
        for i in 0..ids.size() {
            let _cmp =
                base_CmpEQImpl_T_T_424_52daf(*it, NotAssignable::id(ZoneVector::<NotAssignable>::op_index(vector, i)));
            it = it.add(1);
            rt::check!(_cmp, V8_Fatal, c"*it++ == vector[i].id()");
        }
    }

    #[inline]
    pub unsafe fn CheckConsistency_Trivial(
        this: *mut Self,
        vector: *mut ZoneVector<Trivial>,
        ids: initializer_list<i32>,
    ) {
        LiveSet_Trivial::CheckContainsAll(live_set_Trivial(), vector);
        let _cmp = CmpEQImpl_usize_usize(ZoneVector::<Trivial>::size(vector), ids.size());
        rt::check!(_cmp, V8_Fatal, c"vector.size() == ids.size()");
        let mut it = ids.begin();
        for i in 0..ids.size() {
            let _cmp = base_CmpEQImpl_T_T_424_52daf(*it, (*ZoneVector::<Trivial>::op_index(vector, i)).id());
            it = it.add(1);
            rt::check!(_cmp, V8_Fatal, c"*it++ == vector[i].id()");
        }
    }

    #[inline]
    pub unsafe fn Basic_CopyAssignable(this: *mut Self) {
        {
            // Constructor with definition.
            let mut v: ZoneVector<CopyAssignable> = {
                rt::temp!(t_1, CopyAssignable);
                CopyAssignable::ctor(t_1.p(), 1);
                ZoneVector::<CopyAssignable>::new_usize_CopyAssignable_Zone_ptr(
                    1,
                    t_1.live(),
                    WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                        this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                    ),
                )
            };
            let _v = rt::guard(&raw mut v);
            Self::CheckConsistency_CopyAssignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin_: &[1i32] as *const [i32; 1] as *const i32, __size_: 1 },
            );
        }
        LiveSet::<CopyAssignable>::CheckEmpty(live_set_CopyAssignable());
        {
            // Constructor with initializer list.
            let mut v: ZoneVector<CopyAssignable> = {
                rt::temp!(t_2, [CopyAssignable; 3]);
                let a_3 = t_2.p() as *mut CopyAssignable;
                CopyAssignable::ctor(a_3, 1);
                CopyAssignable::ctor(a_3.add(1), 2);
                CopyAssignable::ctor(a_3.add(2), 3);
                ZoneVector::<CopyAssignable>::new_initializer_list_CopyAssignable(
                    initializer_list::<CopyAssignable> { __begin_: t_2.live() as *const CopyAssignable, __size_: 3 },
                    WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                        this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                    ),
                )
            };
            let _v_2 = rt::guard(&raw mut v);
            Self::CheckConsistency_CopyAssignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin_: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size_: 3 },
            );
        }
        LiveSet::<CopyAssignable>::CheckEmpty(live_set_CopyAssignable());
        {
            let mut v1 = optional_ZoneVector_CopyAssignable::__Cr_new_5e35f();
            let _v1 = rt::guard(&raw mut v1);
            {
                rt::temp!(t_4, [CopyAssignable; 3]);
                let a_5 = t_4.p() as *mut CopyAssignable;
                CopyAssignable::ctor(a_5, 1);
                CopyAssignable::ctor(a_5.add(1), 2);
                CopyAssignable::ctor(a_5.add(2), 3);
                optional_ZoneVector_CopyAssignable::emplace_CopyAssignable_Zone_ptr_0(
                    &raw mut v1,
                    initializer_list::<CopyAssignable> { __begin_: t_4.live() as *const CopyAssignable, __size_: 3 },
                    &mut WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                        this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                    ),
                );
            }
            Self::CheckConsistency_CopyAssignable(
                this,
                optional_ZoneVector_CopyAssignable::__Cr_value_cdb01(&raw mut v1),
                initializer_list::<i32> { __begin_: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size_: 3 },
            );
            {
                // Copy assignment with growth.
                rt::local!(v2, ZoneVector<CopyAssignable>);
                ZoneVector::<CopyAssignable>::internal_ctor_ZoneVector_CopyAssignable_ref_41915(
                    v2,
                    optional_ZoneVector_CopyAssignable::__Cr_value_cdb01(&raw mut v1),
                );
                let _v2 = rt::guard(v2);
                __Cr___optional_destruct_base_85709::<ZoneVector<CopyAssignable>>::__Cr_reset_2dfe1(
                    &raw mut v1.base.base.base.base.base.base,
                );
                Self::CheckConsistency_CopyAssignable(
                    this,
                    v2,
                    initializer_list::<i32> { __begin_: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size_: 3 },
                );
            }
            {
                rt::temp!(t_6, [CopyAssignable; 3]);
                let a_7 = t_6.p() as *mut CopyAssignable;
                CopyAssignable::ctor(a_7, 1);
                CopyAssignable::ctor(a_7.add(1), 2);
                CopyAssignable::ctor(a_7.add(2), 3);
                optional_ZoneVector_CopyAssignable::emplace_CopyAssignable_Zone_ptr_0(
                    &raw mut v1,
                    initializer_list::<CopyAssignable> { __begin_: t_6.live() as *const CopyAssignable, __size_: 3 },
                    &mut WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                        this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                    ),
                );
            }
            Self::CheckConsistency_CopyAssignable(
                this,
                optional_ZoneVector_CopyAssignable::__Cr_value_cdb01(&raw mut v1),
                initializer_list::<i32> { __begin_: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size_: 3 },
            );
            // Copy assignment without growth.
            let mut v3: ZoneVector<CopyAssignable> = {
                rt::temp!(t_8, [CopyAssignable; 3]);
                let a_9 = t_8.p() as *mut CopyAssignable;
                CopyAssignable::ctor(a_9, 4);
                CopyAssignable::ctor(a_9.add(1), 5);
                CopyAssignable::ctor(a_9.add(2), 6);
                ZoneVector::<CopyAssignable>::new_initializer_list_CopyAssignable(
                    initializer_list::<CopyAssignable> { __begin_: t_8.live() as *const CopyAssignable, __size_: 3 },
                    WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                        this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                    ),
                )
            };
            let _v3 = rt::guard(&raw mut v3);
            ZoneVector::<CopyAssignable>::internal_op_assign_ZoneVector_CopyAssignable_ref_29260(
                &raw mut v3,
                optional_ZoneVector_CopyAssignable::__Cr_value_cdb01(&raw mut v1),
            );
            __Cr___optional_destruct_base_85709::<ZoneVector<CopyAssignable>>::__Cr_reset_2dfe1(
                &raw mut v1.base.base.base.base.base.base,
            );
            Self::CheckConsistency_CopyAssignable(
                this,
                &raw mut v3,
                initializer_list::<i32> { __begin_: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size_: 3 },
            );
            // Move assignment.
            {
                rt::local!(v4, ZoneVector<CopyAssignable>);
                ZoneVector::<CopyAssignable>::internal_ctor_ZoneVector_CopyAssignable_ref_c078c(v4, &raw mut v3);
                let _v4 = rt::guard(v4);
                Self::CheckConsistency_CopyAssignable(
                    this,
                    v4,
                    initializer_list::<i32> { __begin_: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size_: 3 },
                );
            }
            Self::CheckConsistency_CopyAssignable(this, &raw mut v3, initializer_list::<i32>::new());
        }
        LiveSet::<CopyAssignable>::CheckEmpty(live_set_CopyAssignable());
    }

    #[inline]
    pub unsafe fn Basic_MoveAssignable(this: *mut Self) {
        {
            // Constructor with definition.
            let mut v: ZoneVector<MoveAssignable> = {
                rt::temp!(t_1, MoveAssignable);
                MoveAssignable::ctor(t_1.p(), 1);
                ZoneVector::<MoveAssignable>::new_usize_MoveAssignable_Zone_ptr(
                    1,
                    t_1.live(),
                    WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                        this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                    ),
                )
            };
            let _v = rt::guard(&raw mut v);
            Self::CheckConsistency_MoveAssignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin_: &[1i32] as *const [i32; 1] as *const i32, __size_: 1 },
            );
        }
        LiveSet::<MoveAssignable>::CheckEmpty(live_set_MoveAssignable());
        {
            // Constructor with initializer list.
            let mut v: ZoneVector<MoveAssignable> = {
                rt::temp!(t_2, [MoveAssignable; 3]);
                let a_3 = t_2.p() as *mut MoveAssignable;
                MoveAssignable::ctor(a_3, 1);
                MoveAssignable::ctor(a_3.add(1), 2);
                MoveAssignable::ctor(a_3.add(2), 3);
                ZoneVector::<MoveAssignable>::new_initializer_list_MoveAssignable(
                    initializer_list::<MoveAssignable> { __begin_: t_2.live() as *const MoveAssignable, __size_: 3 },
                    WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                        this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                    ),
                )
            };
            let _v_2 = rt::guard(&raw mut v);
            Self::CheckConsistency_MoveAssignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin_: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size_: 3 },
            );
        }
        LiveSet::<MoveAssignable>::CheckEmpty(live_set_MoveAssignable());
        {
            let mut v1 = optional_ZoneVector_MoveAssignable::__Cr_new_5e35f();
            let _v1 = rt::guard(&raw mut v1);
            {
                rt::temp!(t_4, [MoveAssignable; 3]);
                let a_5 = t_4.p() as *mut MoveAssignable;
                MoveAssignable::ctor(a_5, 1);
                MoveAssignable::ctor(a_5.add(1), 2);
                MoveAssignable::ctor(a_5.add(2), 3);
                optional_ZoneVector_MoveAssignable::emplace_MoveAssignable_Zone_ptr_0(
                    &raw mut v1,
                    initializer_list::<MoveAssignable> { __begin_: t_4.live() as *const MoveAssignable, __size_: 3 },
                    &mut WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                        this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                    ),
                );
            }
            Self::CheckConsistency_MoveAssignable(
                this,
                optional_ZoneVector_MoveAssignable::__Cr_value_cdb01(&raw mut v1),
                initializer_list::<i32> { __begin_: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size_: 3 },
            );
            {
                // Copy assignment with growth.
                rt::local!(v2, ZoneVector<MoveAssignable>);
                ZoneVector::<MoveAssignable>::internal_ctor_ZoneVector_MoveAssignable_ref_64e6d(
                    v2,
                    optional_ZoneVector_MoveAssignable::__Cr_value_cdb01(&raw mut v1),
                );
                let _v2 = rt::guard(v2);
                __Cr___optional_destruct_base_85709::<ZoneVector<MoveAssignable>>::__Cr_reset_d4347(
                    &raw mut v1.base.base.base.base.base.base,
                );
                Self::CheckConsistency_MoveAssignable(
                    this,
                    v2,
                    initializer_list::<i32> { __begin_: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size_: 3 },
                );
            }
            {
                rt::temp!(t_6, [MoveAssignable; 3]);
                let a_7 = t_6.p() as *mut MoveAssignable;
                MoveAssignable::ctor(a_7, 1);
                MoveAssignable::ctor(a_7.add(1), 2);
                MoveAssignable::ctor(a_7.add(2), 3);
                optional_ZoneVector_MoveAssignable::emplace_MoveAssignable_Zone_ptr_0(
                    &raw mut v1,
                    initializer_list::<MoveAssignable> { __begin_: t_6.live() as *const MoveAssignable, __size_: 3 },
                    &mut WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                        this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                    ),
                );
            }
            Self::CheckConsistency_MoveAssignable(
                this,
                optional_ZoneVector_MoveAssignable::__Cr_value_cdb01(&raw mut v1),
                initializer_list::<i32> { __begin_: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size_: 3 },
            );
            // Copy assignment without growth.
            let mut v3: ZoneVector<MoveAssignable> = {
                rt::temp!(t_8, [MoveAssignable; 3]);
                let a_9 = t_8.p() as *mut MoveAssignable;
                MoveAssignable::ctor(a_9, 4);
                MoveAssignable::ctor(a_9.add(1), 5);
                MoveAssignable::ctor(a_9.add(2), 6);
                ZoneVector::<MoveAssignable>::new_initializer_list_MoveAssignable(
                    initializer_list::<MoveAssignable> { __begin_: t_8.live() as *const MoveAssignable, __size_: 3 },
                    WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                        this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                    ),
                )
            };
            let _v3 = rt::guard(&raw mut v3);
            ZoneVector::<MoveAssignable>::internal_op_assign_ZoneVector_MoveAssignable_ref_d0bc3(
                &raw mut v3,
                optional_ZoneVector_MoveAssignable::__Cr_value_cdb01(&raw mut v1),
            );
            __Cr___optional_destruct_base_85709::<ZoneVector<MoveAssignable>>::__Cr_reset_d4347(
                &raw mut v1.base.base.base.base.base.base,
            );
            Self::CheckConsistency_MoveAssignable(
                this,
                &raw mut v3,
                initializer_list::<i32> { __begin_: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size_: 3 },
            );
            // Move assignment.
            {
                rt::local!(v4, ZoneVector<MoveAssignable>);
                ZoneVector::<MoveAssignable>::internal_ctor_ZoneVector_MoveAssignable_ref_74a36(v4, &raw mut v3);
                let _v4 = rt::guard(v4);
                Self::CheckConsistency_MoveAssignable(
                    this,
                    v4,
                    initializer_list::<i32> { __begin_: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size_: 3 },
                );
            }
            Self::CheckConsistency_MoveAssignable(this, &raw mut v3, initializer_list::<i32>::new());
        }
        LiveSet::<MoveAssignable>::CheckEmpty(live_set_MoveAssignable());
    }

    #[inline]
    pub unsafe fn Basic_NotAssignable(this: *mut Self) {
        {
            // Constructor with definition.
            let mut v: ZoneVector<NotAssignable> = {
                rt::temp!(t_1, NotAssignable);
                NotAssignable::ctor(t_1.p(), 1);
                ZoneVector::<NotAssignable>::new_usize_NotAssignable_Zone_ptr(
                    1,
                    t_1.live(),
                    WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                        this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                    ),
                )
            };
            let _v = rt::guard(&raw mut v);
            Self::CheckConsistency_NotAssignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin_: &[1i32] as *const [i32; 1] as *const i32, __size_: 1 },
            );
        }
        LiveSet::<NotAssignable>::CheckEmpty(live_set_NotAssignable());
        {
            // Constructor with initializer list.
            let mut v: ZoneVector<NotAssignable> = {
                rt::temp!(t_2, [NotAssignable; 3]);
                let a_3 = t_2.p() as *mut NotAssignable;
                NotAssignable::ctor(a_3, 1);
                NotAssignable::ctor(a_3.add(1), 2);
                NotAssignable::ctor(a_3.add(2), 3);
                ZoneVector::<NotAssignable>::new_initializer_list_NotAssignable(
                    initializer_list::<NotAssignable> { __begin_: t_2.live() as *const NotAssignable, __size_: 3 },
                    WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                        this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                    ),
                )
            };
            let _v_2 = rt::guard(&raw mut v);
            Self::CheckConsistency_NotAssignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin_: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size_: 3 },
            );
        }
        LiveSet::<NotAssignable>::CheckEmpty(live_set_NotAssignable());
        {
            let mut v1 = optional_ZoneVector_NotAssignable::__Cr_new_5e35f();
            let _v1 = rt::guard(&raw mut v1);
            {
                rt::temp!(t_4, [NotAssignable; 3]);
                let a_5 = t_4.p() as *mut NotAssignable;
                NotAssignable::ctor(a_5, 1);
                NotAssignable::ctor(a_5.add(1), 2);
                NotAssignable::ctor(a_5.add(2), 3);
                optional_ZoneVector_NotAssignable::emplace_NotAssignable_Zone_ptr_0(
                    &raw mut v1,
                    initializer_list::<NotAssignable> { __begin_: t_4.live() as *const NotAssignable, __size_: 3 },
                    &mut WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                        this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                    ),
                );
            }
            Self::CheckConsistency_NotAssignable(
                this,
                optional_ZoneVector_NotAssignable::__Cr_value_cdb01(&raw mut v1),
                initializer_list::<i32> { __begin_: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size_: 3 },
            );
            {
                // Copy assignment with growth.
                rt::local!(v2, ZoneVector<NotAssignable>);
                ZoneVector::<NotAssignable>::internal_ctor_ZoneVector_NotAssignable_ref_3cd75(
                    v2,
                    optional_ZoneVector_NotAssignable::__Cr_value_cdb01(&raw mut v1),
                );
                let _v2 = rt::guard(v2);
                __Cr___optional_destruct_base_85709::<ZoneVector<NotAssignable>>::__Cr_reset_6ceb6(
                    &raw mut v1.base.base.base.base.base.base,
                );
                Self::CheckConsistency_NotAssignable(
                    this,
                    v2,
                    initializer_list::<i32> { __begin_: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size_: 3 },
                );
            }
            {
                rt::temp!(t_6, [NotAssignable; 3]);
                let a_7 = t_6.p() as *mut NotAssignable;
                NotAssignable::ctor(a_7, 1);
                NotAssignable::ctor(a_7.add(1), 2);
                NotAssignable::ctor(a_7.add(2), 3);
                optional_ZoneVector_NotAssignable::emplace_NotAssignable_Zone_ptr_0(
                    &raw mut v1,
                    initializer_list::<NotAssignable> { __begin_: t_6.live() as *const NotAssignable, __size_: 3 },
                    &mut WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                        this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                    ),
                );
            }
            Self::CheckConsistency_NotAssignable(
                this,
                optional_ZoneVector_NotAssignable::__Cr_value_cdb01(&raw mut v1),
                initializer_list::<i32> { __begin_: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size_: 3 },
            );
            // Copy assignment without growth.
            let mut v3: ZoneVector<NotAssignable> = {
                rt::temp!(t_8, [NotAssignable; 3]);
                let a_9 = t_8.p() as *mut NotAssignable;
                NotAssignable::ctor(a_9, 4);
                NotAssignable::ctor(a_9.add(1), 5);
                NotAssignable::ctor(a_9.add(2), 6);
                ZoneVector::<NotAssignable>::new_initializer_list_NotAssignable(
                    initializer_list::<NotAssignable> { __begin_: t_8.live() as *const NotAssignable, __size_: 3 },
                    WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                        this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                    ),
                )
            };
            let _v3 = rt::guard(&raw mut v3);
            ZoneVector::<NotAssignable>::internal_op_assign_ZoneVector_NotAssignable_ref_4edc8(
                &raw mut v3,
                optional_ZoneVector_NotAssignable::__Cr_value_cdb01(&raw mut v1),
            );
            __Cr___optional_destruct_base_85709::<ZoneVector<NotAssignable>>::__Cr_reset_6ceb6(
                &raw mut v1.base.base.base.base.base.base,
            );
            Self::CheckConsistency_NotAssignable(
                this,
                &raw mut v3,
                initializer_list::<i32> { __begin_: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size_: 3 },
            );
            // Move assignment.
            {
                rt::local!(v4, ZoneVector<NotAssignable>);
                ZoneVector::<NotAssignable>::internal_ctor_ZoneVector_NotAssignable_ref_0335b(v4, &raw mut v3);
                let _v4 = rt::guard(v4);
                Self::CheckConsistency_NotAssignable(
                    this,
                    v4,
                    initializer_list::<i32> { __begin_: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size_: 3 },
                );
            }
            Self::CheckConsistency_NotAssignable(this, &raw mut v3, initializer_list::<i32>::new());
        }
        LiveSet::<NotAssignable>::CheckEmpty(live_set_NotAssignable());
    }

    #[inline]
    pub unsafe fn Basic_Trivial(this: *mut Self) {
        // Constructor with definition.
        let mut v = ZoneVector::<Trivial>::new_usize_T_Zone_ptr(
            1,
            Trivial::new(1),
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        Self::CheckConsistency_Trivial(
            this,
            &raw mut v,
            initializer_list::<i32> { __begin_: &[1i32] as *const [i32; 1] as *const i32, __size_: 1 },
        );
        LiveSet_Trivial::CheckEmpty(live_set_Trivial());
        // Constructor with initializer list.
        let mut v = ZoneVector::<Trivial>::new_T_Zone_ptr(
            initializer_list::<Trivial> {
                __begin_: &[Trivial::new(1), Trivial::new(2), Trivial::new(3)] as *const [Trivial; 3] as *const Trivial,
                __size_: 3,
            },
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        Self::CheckConsistency_Trivial(
            this,
            &raw mut v,
            initializer_list::<i32> { __begin_: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size_: 3 },
        );
        LiveSet_Trivial::CheckEmpty(live_set_Trivial());
        {
            let mut v1 = optional_ZoneVector_Trivial::__Cr_new_5e35f();
            let _v1 = rt::guard(&raw mut v1);
            optional_ZoneVector_Trivial::emplace_Trivial_Zone_ptr_0(
                &raw mut v1,
                initializer_list::<Trivial> {
                    __begin_: &[Trivial::new(1), Trivial::new(2), Trivial::new(3)] as *const [Trivial; 3]
                        as *const Trivial,
                    __size_: 3,
                },
                &mut WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                ),
            );
            Self::CheckConsistency_Trivial(
                this,
                optional_ZoneVector_Trivial::__Cr_value_cdb01(&raw mut v1),
                initializer_list::<i32> { __begin_: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size_: 3 },
            );
            {
                // Copy assignment with growth.
                rt::local!(v2, ZoneVector<Trivial>);
                ZoneVector::<Trivial>::internal_ctor_T_c54d3(
                    v2,
                    optional_ZoneVector_Trivial::__Cr_value_cdb01(&raw mut v1),
                );
                __Cr___optional_destruct_base_85709::<ZoneVector<Trivial>>::__Cr_reset_b960d(
                    &raw mut v1.base.base.base.base.base.base,
                );
                Self::CheckConsistency_Trivial(
                    this,
                    v2,
                    initializer_list::<i32> { __begin_: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size_: 3 },
                );
            }
            optional_ZoneVector_Trivial::emplace_Trivial_Zone_ptr_0(
                &raw mut v1,
                initializer_list::<Trivial> {
                    __begin_: &[Trivial::new(1), Trivial::new(2), Trivial::new(3)] as *const [Trivial; 3]
                        as *const Trivial,
                    __size_: 3,
                },
                &mut WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                ),
            );
            Self::CheckConsistency_Trivial(
                this,
                optional_ZoneVector_Trivial::__Cr_value_cdb01(&raw mut v1),
                initializer_list::<i32> { __begin_: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size_: 3 },
            );
            // Copy assignment without growth.
            let mut v3 = ZoneVector::<Trivial>::new_T_Zone_ptr(
                initializer_list::<Trivial> {
                    __begin_: &[Trivial::new(4), Trivial::new(5), Trivial::new(6)] as *const [Trivial; 3]
                        as *const Trivial,
                    __size_: 3,
                },
                WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                ),
            );
            ZoneVector::<Trivial>::internal_op_assign_T_fa537(
                &raw mut v3,
                optional_ZoneVector_Trivial::__Cr_value_cdb01(&raw mut v1),
            );
            __Cr___optional_destruct_base_85709::<ZoneVector<Trivial>>::__Cr_reset_b960d(
                &raw mut v1.base.base.base.base.base.base,
            );
            Self::CheckConsistency_Trivial(
                this,
                &raw mut v3,
                initializer_list::<i32> { __begin_: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size_: 3 },
            );
            // Move assignment.
            {
                rt::local!(v4, ZoneVector<Trivial>);
                ZoneVector::<Trivial>::internal_ctor_T_526a1(v4, &raw mut v3);
                Self::CheckConsistency_Trivial(
                    this,
                    v4,
                    initializer_list::<i32> { __begin_: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size_: 3 },
                );
            }
            Self::CheckConsistency_Trivial(this, &raw mut v3, initializer_list::<i32>::new());
        }
        LiveSet_Trivial::CheckEmpty(live_set_Trivial());
    }

    #[inline]
    pub unsafe fn Assign_CopyAssignable(this: *mut Self) {
        {
            // Assign with sufficient capacity.
            let mut v: ZoneVector<CopyAssignable> = {
                rt::temp!(t_1, [CopyAssignable; 3]);
                let a_2 = t_1.p() as *mut CopyAssignable;
                CopyAssignable::ctor(a_2, 1);
                CopyAssignable::ctor(a_2.add(1), 2);
                CopyAssignable::ctor(a_2.add(2), 3);
                ZoneVector::<CopyAssignable>::new_initializer_list_CopyAssignable(
                    initializer_list::<CopyAssignable> { __begin_: t_1.live() as *const CopyAssignable, __size_: 3 },
                    WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                        this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                    ),
                )
            };
            let _v = rt::guard(&raw mut v);
            {
                rt::temp!(t_3, CopyAssignable);
                CopyAssignable::ctor(t_3.p(), 4);
                ZoneVector::<CopyAssignable>::assign_CopyAssignable_ref(&raw mut v, 2, t_3.live());
            }
            Self::CheckConsistency_CopyAssignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin_: &[4i32, 4] as *const [i32; 2] as *const i32, __size_: 2 },
            );
            // This time, capacity > size.
            {
                rt::temp!(t_4, CopyAssignable);
                CopyAssignable::ctor(t_4.p(), 5);
                ZoneVector::<CopyAssignable>::assign_CopyAssignable_ref(&raw mut v, 3, t_4.live());
            }
            Self::CheckConsistency_CopyAssignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin_: &[5i32, 5, 5] as *const [i32; 3] as *const i32, __size_: 3 },
            );
        }
        {
            // Assign with capacity growth.
            let mut v: ZoneVector<CopyAssignable> = {
                rt::temp!(t_5, [CopyAssignable; 1]);
                CopyAssignable::ctor(t_5.p() as *mut CopyAssignable, 1);
                ZoneVector::<CopyAssignable>::new_initializer_list_CopyAssignable(
                    initializer_list::<CopyAssignable> { __begin_: t_5.live() as *const CopyAssignable, __size_: 1 },
                    WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                        this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                    ),
                )
            };
            let _v_2 = rt::guard(&raw mut v);
            {
                rt::temp!(t_7, CopyAssignable);
                CopyAssignable::ctor(t_7.p(), 4);
                ZoneVector::<CopyAssignable>::assign_CopyAssignable_ref(&raw mut v, 2, t_7.live());
            }
            Self::CheckConsistency_CopyAssignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin_: &[4i32, 4] as *const [i32; 2] as *const i32, __size_: 2 },
            );
        }
        LiveSet::<CopyAssignable>::CheckEmpty(live_set_CopyAssignable());
    }

    #[inline]
    pub unsafe fn Assign_MoveAssignable(this: *mut Self) {
        {
            // Assign with sufficient capacity.
            let mut v: ZoneVector<MoveAssignable> = {
                rt::temp!(t_1, [MoveAssignable; 3]);
                let a_2 = t_1.p() as *mut MoveAssignable;
                MoveAssignable::ctor(a_2, 1);
                MoveAssignable::ctor(a_2.add(1), 2);
                MoveAssignable::ctor(a_2.add(2), 3);
                ZoneVector::<MoveAssignable>::new_initializer_list_MoveAssignable(
                    initializer_list::<MoveAssignable> { __begin_: t_1.live() as *const MoveAssignable, __size_: 3 },
                    WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                        this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                    ),
                )
            };
            let _v = rt::guard(&raw mut v);
            {
                rt::temp!(t_3, MoveAssignable);
                MoveAssignable::ctor(t_3.p(), 4);
                ZoneVector::<MoveAssignable>::assign_MoveAssignable_ref(&raw mut v, 2, t_3.live());
            }
            Self::CheckConsistency_MoveAssignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin_: &[4i32, 4] as *const [i32; 2] as *const i32, __size_: 2 },
            );
            // This time, capacity > size.
            {
                rt::temp!(t_4, MoveAssignable);
                MoveAssignable::ctor(t_4.p(), 5);
                ZoneVector::<MoveAssignable>::assign_MoveAssignable_ref(&raw mut v, 3, t_4.live());
            }
            Self::CheckConsistency_MoveAssignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin_: &[5i32, 5, 5] as *const [i32; 3] as *const i32, __size_: 3 },
            );
        }
        {
            // Assign with capacity growth.
            let mut v: ZoneVector<MoveAssignable> = {
                rt::temp!(t_5, [MoveAssignable; 1]);
                MoveAssignable::ctor(t_5.p() as *mut MoveAssignable, 1);
                ZoneVector::<MoveAssignable>::new_initializer_list_MoveAssignable(
                    initializer_list::<MoveAssignable> { __begin_: t_5.live() as *const MoveAssignable, __size_: 1 },
                    WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                        this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                    ),
                )
            };
            let _v_2 = rt::guard(&raw mut v);
            {
                rt::temp!(t_7, MoveAssignable);
                MoveAssignable::ctor(t_7.p(), 4);
                ZoneVector::<MoveAssignable>::assign_MoveAssignable_ref(&raw mut v, 2, t_7.live());
            }
            Self::CheckConsistency_MoveAssignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin_: &[4i32, 4] as *const [i32; 2] as *const i32, __size_: 2 },
            );
        }
        LiveSet::<MoveAssignable>::CheckEmpty(live_set_MoveAssignable());
    }

    #[inline]
    pub unsafe fn Assign_NotAssignable(this: *mut Self) {
        {
            // Assign with sufficient capacity.
            let mut v: ZoneVector<NotAssignable> = {
                rt::temp!(t_1, [NotAssignable; 3]);
                let a_2 = t_1.p() as *mut NotAssignable;
                NotAssignable::ctor(a_2, 1);
                NotAssignable::ctor(a_2.add(1), 2);
                NotAssignable::ctor(a_2.add(2), 3);
                ZoneVector::<NotAssignable>::new_initializer_list_NotAssignable(
                    initializer_list::<NotAssignable> { __begin_: t_1.live() as *const NotAssignable, __size_: 3 },
                    WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                        this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                    ),
                )
            };
            let _v = rt::guard(&raw mut v);
            {
                rt::temp!(t_3, NotAssignable);
                NotAssignable::ctor(t_3.p(), 4);
                ZoneVector::<NotAssignable>::assign_NotAssignable_ref(&raw mut v, 2, t_3.live());
            }
            Self::CheckConsistency_NotAssignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin_: &[4i32, 4] as *const [i32; 2] as *const i32, __size_: 2 },
            );
            // This time, capacity > size.
            {
                rt::temp!(t_4, NotAssignable);
                NotAssignable::ctor(t_4.p(), 5);
                ZoneVector::<NotAssignable>::assign_NotAssignable_ref(&raw mut v, 3, t_4.live());
            }
            Self::CheckConsistency_NotAssignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin_: &[5i32, 5, 5] as *const [i32; 3] as *const i32, __size_: 3 },
            );
        }
        {
            // Assign with capacity growth.
            let mut v: ZoneVector<NotAssignable> = {
                rt::temp!(t_5, [NotAssignable; 1]);
                NotAssignable::ctor(t_5.p() as *mut NotAssignable, 1);
                ZoneVector::<NotAssignable>::new_initializer_list_NotAssignable(
                    initializer_list::<NotAssignable> { __begin_: t_5.live() as *const NotAssignable, __size_: 1 },
                    WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                        this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                    ),
                )
            };
            let _v_2 = rt::guard(&raw mut v);
            {
                rt::temp!(t_7, NotAssignable);
                NotAssignable::ctor(t_7.p(), 4);
                ZoneVector::<NotAssignable>::assign_NotAssignable_ref(&raw mut v, 2, t_7.live());
            }
            Self::CheckConsistency_NotAssignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin_: &[4i32, 4] as *const [i32; 2] as *const i32, __size_: 2 },
            );
        }
        LiveSet::<NotAssignable>::CheckEmpty(live_set_NotAssignable());
    }

    #[inline]
    pub unsafe fn Assign_Trivial(this: *mut Self) {
        // Assign with sufficient capacity.
        let mut v = ZoneVector::<Trivial>::new_T_Zone_ptr(
            initializer_list::<Trivial> {
                __begin_: &[Trivial::new(1), Trivial::new(2), Trivial::new(3)] as *const [Trivial; 3] as *const Trivial,
                __size_: 3,
            },
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        ZoneVector::<Trivial>::assign(&raw mut v, 2, &Trivial::new(4));
        Self::CheckConsistency_Trivial(
            this,
            &raw mut v,
            initializer_list::<i32> { __begin_: &[4i32, 4] as *const [i32; 2] as *const i32, __size_: 2 },
        );
        // This time, capacity > size.
        ZoneVector::<Trivial>::assign(&raw mut v, 3, &Trivial::new(5));
        Self::CheckConsistency_Trivial(
            this,
            &raw mut v,
            initializer_list::<i32> { __begin_: &[5i32, 5, 5] as *const [i32; 3] as *const i32, __size_: 3 },
        );
        // Assign with capacity growth.
        let mut v = ZoneVector::<Trivial>::new_T_Zone_ptr(
            initializer_list::<Trivial> {
                __begin_: &[Trivial::new(1)] as *const [Trivial; 1] as *const Trivial,
                __size_: 1,
            },
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        ZoneVector::<Trivial>::assign(&raw mut v, 2, &Trivial::new(4));
        Self::CheckConsistency_Trivial(
            this,
            &raw mut v,
            initializer_list::<i32> { __begin_: &[4i32, 4] as *const [i32; 2] as *const i32, __size_: 2 },
        );
        LiveSet_Trivial::CheckEmpty(live_set_Trivial());
    }

    #[inline]
    pub unsafe fn Insert_CopyAssignable(this: *mut Self) {
        // Check that we can insert (by iterator) in the right positions.
        {
            let mut v: ZoneVector<CopyAssignable> = {
                rt::temp!(t_1, [CopyAssignable; 2]);
                let a_2 = t_1.p() as *mut CopyAssignable;
                CopyAssignable::ctor(a_2, 2);
                CopyAssignable::ctor(a_2.add(1), 4);
                ZoneVector::<CopyAssignable>::new_initializer_list_CopyAssignable(
                    initializer_list::<CopyAssignable> { __begin_: t_1.live() as *const CopyAssignable, __size_: 2 },
                    WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                        this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                    ),
                )
            };
            let _v = rt::guard(&raw mut v);
            {
                let mut src1 = rt::room!([CopyAssignable; 1]);
                CopyAssignable::ctor(&raw mut src1 as *mut CopyAssignable, 1);
                let _src1 = rt::guard(&raw mut src1);
                let mut src3 = rt::room!([CopyAssignable; 1]);
                CopyAssignable::ctor(&raw mut src3 as *mut CopyAssignable, 3);
                let _src3 = rt::guard(&raw mut src3);
                let mut src5 = rt::room!([CopyAssignable; 1]);
                CopyAssignable::ctor(&raw mut src5 as *mut CopyAssignable, 5);
                let _src5 = rt::guard(&raw mut src5);
                ZoneVector::<CopyAssignable>::insert_3cd3(
                    &raw mut v,
                    ZoneVector::<CopyAssignable>::at(&raw mut v, 0),
                    &raw mut src1 as *mut CopyAssignable,
                    __Cr_end_T_28_6c3bd::<CopyAssignable, 1>(&raw mut src1),
                );
                ZoneVector::<CopyAssignable>::insert_3cd3(
                    &raw mut v,
                    ZoneVector::<CopyAssignable>::at(&raw mut v, 2),
                    &raw mut src3 as *mut CopyAssignable,
                    __Cr_end_T_28_6c3bd::<CopyAssignable, 1>(&raw mut src3),
                );
                ZoneVector::<CopyAssignable>::insert_3cd3(
                    &raw mut v,
                    ZoneVector::<CopyAssignable>::end(&raw mut v),
                    &raw mut src5 as *mut CopyAssignable,
                    __Cr_end_T_28_6c3bd::<CopyAssignable, 1>(&raw mut src5),
                );
            }
            Self::CheckConsistency_CopyAssignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin_: &[1i32, 2, 3, 4, 5] as *const [i32; 5] as *const i32, __size_: 5 },
            );
        }
        // Check that we can insert (by count) in the right positions.
        {
            let mut v: ZoneVector<CopyAssignable> = {
                rt::temp!(t_3, [CopyAssignable; 2]);
                let a_4 = t_3.p() as *mut CopyAssignable;
                CopyAssignable::ctor(a_4, 2);
                CopyAssignable::ctor(a_4.add(1), 4);
                ZoneVector::<CopyAssignable>::new_initializer_list_CopyAssignable(
                    initializer_list::<CopyAssignable> { __begin_: t_3.live() as *const CopyAssignable, __size_: 2 },
                    WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                        this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                    ),
                )
            };
            let _v_2 = rt::guard(&raw mut v);
            {
                rt::temp!(t_5, CopyAssignable);
                ZoneVector::<CopyAssignable>::insert_CopyAssignable_ptr(
                    &raw mut v,
                    ZoneVector::<CopyAssignable>::at(&raw mut v, 0),
                    1,
                    {
                        CopyAssignable::ctor(t_5.p(), 1);
                        t_5.live()
                    },
                );
            }
            {
                rt::temp!(t_6, CopyAssignable);
                ZoneVector::<CopyAssignable>::insert_CopyAssignable_ptr(
                    &raw mut v,
                    ZoneVector::<CopyAssignable>::at(&raw mut v, 2),
                    1,
                    {
                        CopyAssignable::ctor(t_6.p(), 3);
                        t_6.live()
                    },
                );
            }
            {
                rt::temp!(t_7, CopyAssignable);
                ZoneVector::<CopyAssignable>::insert_CopyAssignable_ptr(
                    &raw mut v,
                    ZoneVector::<CopyAssignable>::end(&raw mut v),
                    1,
                    {
                        CopyAssignable::ctor(t_7.p(), 5);
                        t_7.live()
                    },
                );
            }
            Self::CheckConsistency_CopyAssignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin_: &[1i32, 2, 3, 4, 5] as *const [i32; 5] as *const i32, __size_: 5 },
            );
        }
        // Test the "insufficient capacity" case in PrepareForInsertion.
        {
            let mut v = ZoneVector::<CopyAssignable>::new(WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ));
            let _v_3 = rt::guard(&raw mut v);
            let _cmp = CmpEQImpl_i32_usize(0, ZoneVector::<CopyAssignable>::capacity(&raw const v));
            rt::check!(_cmp, V8_Fatal, c"0 == v.capacity()");
            {
                rt::temp!(t_8, CopyAssignable);
                ZoneVector::<CopyAssignable>::insert_CopyAssignable_ptr(
                    &raw mut v,
                    ZoneVector::<CopyAssignable>::begin(&raw mut v),
                    1,
                    {
                        CopyAssignable::ctor(t_8.p(), 5);
                        t_8.live()
                    },
                );
            }
            Self::CheckConsistency_CopyAssignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin_: &[5i32] as *const [i32; 1] as *const i32, __size_: 1 },
            );
            {
                let mut src = rt::room!([CopyAssignable; 4]);
                CopyAssignable::ctor(&raw mut src as *mut CopyAssignable, 1);
                CopyAssignable::ctor((&raw mut src as *mut CopyAssignable).add(1), 2);
                CopyAssignable::ctor((&raw mut src as *mut CopyAssignable).add(2), 3);
                CopyAssignable::ctor((&raw mut src as *mut CopyAssignable).add(3), 4);
                let _src = rt::guard(&raw mut src);
                ZoneVector::<CopyAssignable>::insert_3cd3(
                    &raw mut v,
                    ZoneVector::<CopyAssignable>::begin(&raw mut v),
                    &raw mut src as *mut CopyAssignable,
                    __Cr_end_T_28_6c3bd::<CopyAssignable, 4>(&raw mut src),
                );
            }
            Self::CheckConsistency_CopyAssignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin_: &[1i32, 2, 3, 4, 5] as *const [i32; 5] as *const i32, __size_: 5 },
            );
        }
        // Test "case 1" of sufficient capacity in PrepareForInsertion.
        {
            let mut v: ZoneVector<CopyAssignable> = {
                rt::temp!(t_9, [CopyAssignable; 5]);
                let a_10 = t_9.p() as *mut CopyAssignable;
                CopyAssignable::ctor(a_10, 1);
                CopyAssignable::ctor(a_10.add(1), 2);
                CopyAssignable::ctor(a_10.add(2), 3);
                CopyAssignable::ctor(a_10.add(3), 4);
                CopyAssignable::ctor(a_10.add(4), 5);
                ZoneVector::<CopyAssignable>::new_initializer_list_CopyAssignable(
                    initializer_list::<CopyAssignable> { __begin_: t_9.live() as *const CopyAssignable, __size_: 5 },
                    WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                        this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                    ),
                )
            };
            let _v_4 = rt::guard(&raw mut v);
            ZoneVector::<CopyAssignable>::internal_reserve_usize_ec248(&raw mut v, 10);
            let _cmp = CmpEQImpl_i32_usize(10, ZoneVector::<CopyAssignable>::capacity(&raw const v));
            rt::check!(_cmp, V8_Fatal, c"10 == v.capacity()");
            Self::CheckConsistency_CopyAssignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin_: &[1i32, 2, 3, 4, 5] as *const [i32; 5] as *const i32, __size_: 5 },
            );
            {
                let mut src = rt::room!([CopyAssignable; 4]);
                CopyAssignable::ctor(&raw mut src as *mut CopyAssignable, 11);
                CopyAssignable::ctor((&raw mut src as *mut CopyAssignable).add(1), 12);
                CopyAssignable::ctor((&raw mut src as *mut CopyAssignable).add(2), 13);
                CopyAssignable::ctor((&raw mut src as *mut CopyAssignable).add(3), 14);
                let _src_2 = rt::guard(&raw mut src);
                ZoneVector::<CopyAssignable>::insert_3cd3(
                    &raw mut v,
                    ZoneVector::<CopyAssignable>::at(&raw mut v, 3),
                    &raw mut src as *mut CopyAssignable,
                    __Cr_end_T_28_6c3bd::<CopyAssignable, 4>(&raw mut src),
                );
            }
            Self::CheckConsistency_CopyAssignable(
                this,
                &raw mut v,
                initializer_list::<i32> {
                    __begin_: &[1i32, 2, 3, 11, 12, 13, 14, 4, 5] as *const [i32; 9] as *const i32,
                    __size_: 9,
                },
            );
        }
        // Test "case 2" of sufficient capacity in PrepareForInsertion.
        {
            let mut v: ZoneVector<CopyAssignable> = {
                rt::temp!(t_11, [CopyAssignable; 5]);
                let a_12 = t_11.p() as *mut CopyAssignable;
                CopyAssignable::ctor(a_12, 1);
                CopyAssignable::ctor(a_12.add(1), 2);
                CopyAssignable::ctor(a_12.add(2), 3);
                CopyAssignable::ctor(a_12.add(3), 4);
                CopyAssignable::ctor(a_12.add(4), 5);
                ZoneVector::<CopyAssignable>::new_initializer_list_CopyAssignable(
                    initializer_list::<CopyAssignable> { __begin_: t_11.live() as *const CopyAssignable, __size_: 5 },
                    WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                        this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                    ),
                )
            };
            let _v_5 = rt::guard(&raw mut v);
            ZoneVector::<CopyAssignable>::internal_reserve_usize_ec248(&raw mut v, 10);
            {
                let mut src = rt::room!([CopyAssignable; 2]);
                CopyAssignable::ctor(&raw mut src as *mut CopyAssignable, 11);
                CopyAssignable::ctor((&raw mut src as *mut CopyAssignable).add(1), 12);
                let _src_3 = rt::guard(&raw mut src);
                ZoneVector::<CopyAssignable>::insert_3cd3(
                    &raw mut v,
                    ZoneVector::<CopyAssignable>::at(&raw mut v, 2),
                    &raw mut src as *mut CopyAssignable,
                    __Cr_end_T_28_6c3bd::<CopyAssignable, 2>(&raw mut src),
                );
            }
            Self::CheckConsistency_CopyAssignable(
                this,
                &raw mut v,
                initializer_list::<i32> {
                    __begin_: &[1i32, 2, 11, 12, 3, 4, 5] as *const [i32; 7] as *const i32,
                    __size_: 7,
                },
            );
        }
        LiveSet::<CopyAssignable>::CheckEmpty(live_set_CopyAssignable());
        // For good measure, test the edge case where we're inserting exactly
        // as many elements as we're moving.
        {
            let mut v: ZoneVector<CopyAssignable> = {
                rt::temp!(t_13, [CopyAssignable; 4]);
                let a_14 = t_13.p() as *mut CopyAssignable;
                CopyAssignable::ctor(a_14, 1);
                CopyAssignable::ctor(a_14.add(1), 2);
                CopyAssignable::ctor(a_14.add(2), 3);
                CopyAssignable::ctor(a_14.add(3), 4);
                ZoneVector::<CopyAssignable>::new_initializer_list_CopyAssignable(
                    initializer_list::<CopyAssignable> { __begin_: t_13.live() as *const CopyAssignable, __size_: 4 },
                    WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                        this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                    ),
                )
            };
            let _v_6 = rt::guard(&raw mut v);
            ZoneVector::<CopyAssignable>::internal_reserve_usize_ec248(&raw mut v, 10);
            {
                let mut src = rt::room!([CopyAssignable; 2]);
                CopyAssignable::ctor(&raw mut src as *mut CopyAssignable, 11);
                CopyAssignable::ctor((&raw mut src as *mut CopyAssignable).add(1), 12);
                let _src_4 = rt::guard(&raw mut src);
                ZoneVector::<CopyAssignable>::insert_3cd3(
                    &raw mut v,
                    ZoneVector::<CopyAssignable>::at(&raw mut v, 2),
                    &raw mut src as *mut CopyAssignable,
                    __Cr_end_T_28_6c3bd::<CopyAssignable, 2>(&raw mut src),
                );
            }
        }
    }

    #[inline]
    pub unsafe fn Insert_MoveAssignable(this: *mut Self) {
        // Check that we can insert (by iterator) in the right positions.
        {
            let mut v: ZoneVector<MoveAssignable> = {
                rt::temp!(t_1, [MoveAssignable; 2]);
                let a_2 = t_1.p() as *mut MoveAssignable;
                MoveAssignable::ctor(a_2, 2);
                MoveAssignable::ctor(a_2.add(1), 4);
                ZoneVector::<MoveAssignable>::new_initializer_list_MoveAssignable(
                    initializer_list::<MoveAssignable> { __begin_: t_1.live() as *const MoveAssignable, __size_: 2 },
                    WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                        this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                    ),
                )
            };
            let _v = rt::guard(&raw mut v);
            {
                let mut src1 = rt::room!([MoveAssignable; 1]);
                MoveAssignable::ctor(&raw mut src1 as *mut MoveAssignable, 1);
                let _src1 = rt::guard(&raw mut src1);
                let mut src3 = rt::room!([MoveAssignable; 1]);
                MoveAssignable::ctor(&raw mut src3 as *mut MoveAssignable, 3);
                let _src3 = rt::guard(&raw mut src3);
                let mut src5 = rt::room!([MoveAssignable; 1]);
                MoveAssignable::ctor(&raw mut src5 as *mut MoveAssignable, 5);
                let _src5 = rt::guard(&raw mut src5);
                ZoneVector::<MoveAssignable>::insert_5de8(
                    &raw mut v,
                    ZoneVector::<MoveAssignable>::at(&raw mut v, 0),
                    &raw mut src1 as *mut MoveAssignable,
                    __Cr_end_T_28_6c3bd::<MoveAssignable, 1>(&raw mut src1),
                );
                ZoneVector::<MoveAssignable>::insert_5de8(
                    &raw mut v,
                    ZoneVector::<MoveAssignable>::at(&raw mut v, 2),
                    &raw mut src3 as *mut MoveAssignable,
                    __Cr_end_T_28_6c3bd::<MoveAssignable, 1>(&raw mut src3),
                );
                ZoneVector::<MoveAssignable>::insert_5de8(
                    &raw mut v,
                    ZoneVector::<MoveAssignable>::end(&raw mut v),
                    &raw mut src5 as *mut MoveAssignable,
                    __Cr_end_T_28_6c3bd::<MoveAssignable, 1>(&raw mut src5),
                );
            }
            Self::CheckConsistency_MoveAssignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin_: &[1i32, 2, 3, 4, 5] as *const [i32; 5] as *const i32, __size_: 5 },
            );
        }
        // Check that we can insert (by count) in the right positions.
        {
            let mut v: ZoneVector<MoveAssignable> = {
                rt::temp!(t_3, [MoveAssignable; 2]);
                let a_4 = t_3.p() as *mut MoveAssignable;
                MoveAssignable::ctor(a_4, 2);
                MoveAssignable::ctor(a_4.add(1), 4);
                ZoneVector::<MoveAssignable>::new_initializer_list_MoveAssignable(
                    initializer_list::<MoveAssignable> { __begin_: t_3.live() as *const MoveAssignable, __size_: 2 },
                    WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                        this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                    ),
                )
            };
            let _v_2 = rt::guard(&raw mut v);
            {
                rt::temp!(t_5, MoveAssignable);
                ZoneVector::<MoveAssignable>::insert_MoveAssignable_ptr(
                    &raw mut v,
                    ZoneVector::<MoveAssignable>::at(&raw mut v, 0),
                    1,
                    {
                        MoveAssignable::ctor(t_5.p(), 1);
                        t_5.live()
                    },
                );
            }
            {
                rt::temp!(t_6, MoveAssignable);
                ZoneVector::<MoveAssignable>::insert_MoveAssignable_ptr(
                    &raw mut v,
                    ZoneVector::<MoveAssignable>::at(&raw mut v, 2),
                    1,
                    {
                        MoveAssignable::ctor(t_6.p(), 3);
                        t_6.live()
                    },
                );
            }
            {
                rt::temp!(t_7, MoveAssignable);
                ZoneVector::<MoveAssignable>::insert_MoveAssignable_ptr(
                    &raw mut v,
                    ZoneVector::<MoveAssignable>::end(&raw mut v),
                    1,
                    {
                        MoveAssignable::ctor(t_7.p(), 5);
                        t_7.live()
                    },
                );
            }
            Self::CheckConsistency_MoveAssignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin_: &[1i32, 2, 3, 4, 5] as *const [i32; 5] as *const i32, __size_: 5 },
            );
        }
        // Test the "insufficient capacity" case in PrepareForInsertion.
        {
            let mut v = ZoneVector::<MoveAssignable>::new(WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ));
            let _v_3 = rt::guard(&raw mut v);
            let _cmp = CmpEQImpl_i32_usize(0, ZoneVector::<MoveAssignable>::capacity(&raw const v));
            rt::check!(_cmp, V8_Fatal, c"0 == v.capacity()");
            {
                rt::temp!(t_8, MoveAssignable);
                ZoneVector::<MoveAssignable>::insert_MoveAssignable_ptr(
                    &raw mut v,
                    ZoneVector::<MoveAssignable>::begin(&raw mut v),
                    1,
                    {
                        MoveAssignable::ctor(t_8.p(), 5);
                        t_8.live()
                    },
                );
            }
            Self::CheckConsistency_MoveAssignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin_: &[5i32] as *const [i32; 1] as *const i32, __size_: 1 },
            );
            {
                let mut src = rt::room!([MoveAssignable; 4]);
                MoveAssignable::ctor(&raw mut src as *mut MoveAssignable, 1);
                MoveAssignable::ctor((&raw mut src as *mut MoveAssignable).add(1), 2);
                MoveAssignable::ctor((&raw mut src as *mut MoveAssignable).add(2), 3);
                MoveAssignable::ctor((&raw mut src as *mut MoveAssignable).add(3), 4);
                let _src = rt::guard(&raw mut src);
                ZoneVector::<MoveAssignable>::insert_5de8(
                    &raw mut v,
                    ZoneVector::<MoveAssignable>::begin(&raw mut v),
                    &raw mut src as *mut MoveAssignable,
                    __Cr_end_T_28_6c3bd::<MoveAssignable, 4>(&raw mut src),
                );
            }
            Self::CheckConsistency_MoveAssignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin_: &[1i32, 2, 3, 4, 5] as *const [i32; 5] as *const i32, __size_: 5 },
            );
        }
        // Test "case 1" of sufficient capacity in PrepareForInsertion.
        {
            let mut v: ZoneVector<MoveAssignable> = {
                rt::temp!(t_9, [MoveAssignable; 5]);
                let a_10 = t_9.p() as *mut MoveAssignable;
                MoveAssignable::ctor(a_10, 1);
                MoveAssignable::ctor(a_10.add(1), 2);
                MoveAssignable::ctor(a_10.add(2), 3);
                MoveAssignable::ctor(a_10.add(3), 4);
                MoveAssignable::ctor(a_10.add(4), 5);
                ZoneVector::<MoveAssignable>::new_initializer_list_MoveAssignable(
                    initializer_list::<MoveAssignable> { __begin_: t_9.live() as *const MoveAssignable, __size_: 5 },
                    WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                        this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                    ),
                )
            };
            let _v_4 = rt::guard(&raw mut v);
            ZoneVector::<MoveAssignable>::internal_reserve_usize_2566e(&raw mut v, 10);
            let _cmp = CmpEQImpl_i32_usize(10, ZoneVector::<MoveAssignable>::capacity(&raw const v));
            rt::check!(_cmp, V8_Fatal, c"10 == v.capacity()");
            Self::CheckConsistency_MoveAssignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin_: &[1i32, 2, 3, 4, 5] as *const [i32; 5] as *const i32, __size_: 5 },
            );
            {
                let mut src = rt::room!([MoveAssignable; 4]);
                MoveAssignable::ctor(&raw mut src as *mut MoveAssignable, 11);
                MoveAssignable::ctor((&raw mut src as *mut MoveAssignable).add(1), 12);
                MoveAssignable::ctor((&raw mut src as *mut MoveAssignable).add(2), 13);
                MoveAssignable::ctor((&raw mut src as *mut MoveAssignable).add(3), 14);
                let _src_2 = rt::guard(&raw mut src);
                ZoneVector::<MoveAssignable>::insert_5de8(
                    &raw mut v,
                    ZoneVector::<MoveAssignable>::at(&raw mut v, 3),
                    &raw mut src as *mut MoveAssignable,
                    __Cr_end_T_28_6c3bd::<MoveAssignable, 4>(&raw mut src),
                );
            }
            Self::CheckConsistency_MoveAssignable(
                this,
                &raw mut v,
                initializer_list::<i32> {
                    __begin_: &[1i32, 2, 3, 11, 12, 13, 14, 4, 5] as *const [i32; 9] as *const i32,
                    __size_: 9,
                },
            );
        }
        // Test "case 2" of sufficient capacity in PrepareForInsertion.
        {
            let mut v: ZoneVector<MoveAssignable> = {
                rt::temp!(t_11, [MoveAssignable; 5]);
                let a_12 = t_11.p() as *mut MoveAssignable;
                MoveAssignable::ctor(a_12, 1);
                MoveAssignable::ctor(a_12.add(1), 2);
                MoveAssignable::ctor(a_12.add(2), 3);
                MoveAssignable::ctor(a_12.add(3), 4);
                MoveAssignable::ctor(a_12.add(4), 5);
                ZoneVector::<MoveAssignable>::new_initializer_list_MoveAssignable(
                    initializer_list::<MoveAssignable> { __begin_: t_11.live() as *const MoveAssignable, __size_: 5 },
                    WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                        this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                    ),
                )
            };
            let _v_5 = rt::guard(&raw mut v);
            ZoneVector::<MoveAssignable>::internal_reserve_usize_2566e(&raw mut v, 10);
            {
                let mut src = rt::room!([MoveAssignable; 2]);
                MoveAssignable::ctor(&raw mut src as *mut MoveAssignable, 11);
                MoveAssignable::ctor((&raw mut src as *mut MoveAssignable).add(1), 12);
                let _src_3 = rt::guard(&raw mut src);
                ZoneVector::<MoveAssignable>::insert_5de8(
                    &raw mut v,
                    ZoneVector::<MoveAssignable>::at(&raw mut v, 2),
                    &raw mut src as *mut MoveAssignable,
                    __Cr_end_T_28_6c3bd::<MoveAssignable, 2>(&raw mut src),
                );
            }
            Self::CheckConsistency_MoveAssignable(
                this,
                &raw mut v,
                initializer_list::<i32> {
                    __begin_: &[1i32, 2, 11, 12, 3, 4, 5] as *const [i32; 7] as *const i32,
                    __size_: 7,
                },
            );
        }
        LiveSet::<MoveAssignable>::CheckEmpty(live_set_MoveAssignable());
        // For good measure, test the edge case where we're inserting exactly
        // as many elements as we're moving.
        {
            let mut v: ZoneVector<MoveAssignable> = {
                rt::temp!(t_13, [MoveAssignable; 4]);
                let a_14 = t_13.p() as *mut MoveAssignable;
                MoveAssignable::ctor(a_14, 1);
                MoveAssignable::ctor(a_14.add(1), 2);
                MoveAssignable::ctor(a_14.add(2), 3);
                MoveAssignable::ctor(a_14.add(3), 4);
                ZoneVector::<MoveAssignable>::new_initializer_list_MoveAssignable(
                    initializer_list::<MoveAssignable> { __begin_: t_13.live() as *const MoveAssignable, __size_: 4 },
                    WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                        this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                    ),
                )
            };
            let _v_6 = rt::guard(&raw mut v);
            ZoneVector::<MoveAssignable>::internal_reserve_usize_2566e(&raw mut v, 10);
            {
                let mut src = rt::room!([MoveAssignable; 2]);
                MoveAssignable::ctor(&raw mut src as *mut MoveAssignable, 11);
                MoveAssignable::ctor((&raw mut src as *mut MoveAssignable).add(1), 12);
                let _src_4 = rt::guard(&raw mut src);
                ZoneVector::<MoveAssignable>::insert_5de8(
                    &raw mut v,
                    ZoneVector::<MoveAssignable>::at(&raw mut v, 2),
                    &raw mut src as *mut MoveAssignable,
                    __Cr_end_T_28_6c3bd::<MoveAssignable, 2>(&raw mut src),
                );
            }
        }
    }

    #[inline]
    pub unsafe fn Insert_NotAssignable(this: *mut Self) {
        // Check that we can insert (by iterator) in the right positions.
        {
            let mut v: ZoneVector<NotAssignable> = {
                rt::temp!(t_1, [NotAssignable; 2]);
                let a_2 = t_1.p() as *mut NotAssignable;
                NotAssignable::ctor(a_2, 2);
                NotAssignable::ctor(a_2.add(1), 4);
                ZoneVector::<NotAssignable>::new_initializer_list_NotAssignable(
                    initializer_list::<NotAssignable> { __begin_: t_1.live() as *const NotAssignable, __size_: 2 },
                    WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                        this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                    ),
                )
            };
            let _v = rt::guard(&raw mut v);
            {
                let mut src1 = rt::room!([NotAssignable; 1]);
                NotAssignable::ctor(&raw mut src1 as *mut NotAssignable, 1);
                let _src1 = rt::guard(&raw mut src1);
                let mut src3 = rt::room!([NotAssignable; 1]);
                NotAssignable::ctor(&raw mut src3 as *mut NotAssignable, 3);
                let _src3 = rt::guard(&raw mut src3);
                let mut src5 = rt::room!([NotAssignable; 1]);
                NotAssignable::ctor(&raw mut src5 as *mut NotAssignable, 5);
                let _src5 = rt::guard(&raw mut src5);
                ZoneVector::<NotAssignable>::insert_5ac9(
                    &raw mut v,
                    ZoneVector::<NotAssignable>::at(&raw mut v, 0),
                    &raw mut src1 as *mut NotAssignable,
                    __Cr_end_T_28_6c3bd::<NotAssignable, 1>(&raw mut src1),
                );
                ZoneVector::<NotAssignable>::insert_5ac9(
                    &raw mut v,
                    ZoneVector::<NotAssignable>::at(&raw mut v, 2),
                    &raw mut src3 as *mut NotAssignable,
                    __Cr_end_T_28_6c3bd::<NotAssignable, 1>(&raw mut src3),
                );
                ZoneVector::<NotAssignable>::insert_5ac9(
                    &raw mut v,
                    ZoneVector::<NotAssignable>::end(&raw mut v),
                    &raw mut src5 as *mut NotAssignable,
                    __Cr_end_T_28_6c3bd::<NotAssignable, 1>(&raw mut src5),
                );
            }
            Self::CheckConsistency_NotAssignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin_: &[1i32, 2, 3, 4, 5] as *const [i32; 5] as *const i32, __size_: 5 },
            );
        }
        // Check that we can insert (by count) in the right positions.
        {
            let mut v: ZoneVector<NotAssignable> = {
                rt::temp!(t_3, [NotAssignable; 2]);
                let a_4 = t_3.p() as *mut NotAssignable;
                NotAssignable::ctor(a_4, 2);
                NotAssignable::ctor(a_4.add(1), 4);
                ZoneVector::<NotAssignable>::new_initializer_list_NotAssignable(
                    initializer_list::<NotAssignable> { __begin_: t_3.live() as *const NotAssignable, __size_: 2 },
                    WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                        this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                    ),
                )
            };
            let _v_2 = rt::guard(&raw mut v);
            {
                rt::temp!(t_5, NotAssignable);
                ZoneVector::<NotAssignable>::insert_NotAssignable_ptr(
                    &raw mut v,
                    ZoneVector::<NotAssignable>::at(&raw mut v, 0),
                    1,
                    {
                        NotAssignable::ctor(t_5.p(), 1);
                        t_5.live()
                    },
                );
            }
            {
                rt::temp!(t_6, NotAssignable);
                ZoneVector::<NotAssignable>::insert_NotAssignable_ptr(
                    &raw mut v,
                    ZoneVector::<NotAssignable>::at(&raw mut v, 2),
                    1,
                    {
                        NotAssignable::ctor(t_6.p(), 3);
                        t_6.live()
                    },
                );
            }
            {
                rt::temp!(t_7, NotAssignable);
                ZoneVector::<NotAssignable>::insert_NotAssignable_ptr(
                    &raw mut v,
                    ZoneVector::<NotAssignable>::end(&raw mut v),
                    1,
                    {
                        NotAssignable::ctor(t_7.p(), 5);
                        t_7.live()
                    },
                );
            }
            Self::CheckConsistency_NotAssignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin_: &[1i32, 2, 3, 4, 5] as *const [i32; 5] as *const i32, __size_: 5 },
            );
        }
        // Test the "insufficient capacity" case in PrepareForInsertion.
        {
            let mut v = ZoneVector::<NotAssignable>::new(WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ));
            let _v_3 = rt::guard(&raw mut v);
            let _cmp = CmpEQImpl_i32_usize(0, ZoneVector::<NotAssignable>::capacity(&raw const v));
            rt::check!(_cmp, V8_Fatal, c"0 == v.capacity()");
            {
                rt::temp!(t_8, NotAssignable);
                ZoneVector::<NotAssignable>::insert_NotAssignable_ptr(
                    &raw mut v,
                    ZoneVector::<NotAssignable>::begin(&raw mut v),
                    1,
                    {
                        NotAssignable::ctor(t_8.p(), 5);
                        t_8.live()
                    },
                );
            }
            Self::CheckConsistency_NotAssignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin_: &[5i32] as *const [i32; 1] as *const i32, __size_: 1 },
            );
            {
                let mut src = rt::room!([NotAssignable; 4]);
                NotAssignable::ctor(&raw mut src as *mut NotAssignable, 1);
                NotAssignable::ctor((&raw mut src as *mut NotAssignable).add(1), 2);
                NotAssignable::ctor((&raw mut src as *mut NotAssignable).add(2), 3);
                NotAssignable::ctor((&raw mut src as *mut NotAssignable).add(3), 4);
                let _src = rt::guard(&raw mut src);
                ZoneVector::<NotAssignable>::insert_5ac9(
                    &raw mut v,
                    ZoneVector::<NotAssignable>::begin(&raw mut v),
                    &raw mut src as *mut NotAssignable,
                    __Cr_end_T_28_6c3bd::<NotAssignable, 4>(&raw mut src),
                );
            }
            Self::CheckConsistency_NotAssignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin_: &[1i32, 2, 3, 4, 5] as *const [i32; 5] as *const i32, __size_: 5 },
            );
        }
        // Test "case 1" of sufficient capacity in PrepareForInsertion.
        {
            let mut v: ZoneVector<NotAssignable> = {
                rt::temp!(t_9, [NotAssignable; 5]);
                let a_10 = t_9.p() as *mut NotAssignable;
                NotAssignable::ctor(a_10, 1);
                NotAssignable::ctor(a_10.add(1), 2);
                NotAssignable::ctor(a_10.add(2), 3);
                NotAssignable::ctor(a_10.add(3), 4);
                NotAssignable::ctor(a_10.add(4), 5);
                ZoneVector::<NotAssignable>::new_initializer_list_NotAssignable(
                    initializer_list::<NotAssignable> { __begin_: t_9.live() as *const NotAssignable, __size_: 5 },
                    WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                        this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                    ),
                )
            };
            let _v_4 = rt::guard(&raw mut v);
            ZoneVector::<NotAssignable>::internal_reserve_usize_5f54c(&raw mut v, 10);
            let _cmp = CmpEQImpl_i32_usize(10, ZoneVector::<NotAssignable>::capacity(&raw const v));
            rt::check!(_cmp, V8_Fatal, c"10 == v.capacity()");
            Self::CheckConsistency_NotAssignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin_: &[1i32, 2, 3, 4, 5] as *const [i32; 5] as *const i32, __size_: 5 },
            );
            {
                let mut src = rt::room!([NotAssignable; 4]);
                NotAssignable::ctor(&raw mut src as *mut NotAssignable, 11);
                NotAssignable::ctor((&raw mut src as *mut NotAssignable).add(1), 12);
                NotAssignable::ctor((&raw mut src as *mut NotAssignable).add(2), 13);
                NotAssignable::ctor((&raw mut src as *mut NotAssignable).add(3), 14);
                let _src_2 = rt::guard(&raw mut src);
                ZoneVector::<NotAssignable>::insert_5ac9(
                    &raw mut v,
                    ZoneVector::<NotAssignable>::at(&raw mut v, 3),
                    &raw mut src as *mut NotAssignable,
                    __Cr_end_T_28_6c3bd::<NotAssignable, 4>(&raw mut src),
                );
            }
            Self::CheckConsistency_NotAssignable(
                this,
                &raw mut v,
                initializer_list::<i32> {
                    __begin_: &[1i32, 2, 3, 11, 12, 13, 14, 4, 5] as *const [i32; 9] as *const i32,
                    __size_: 9,
                },
            );
        }
        // Test "case 2" of sufficient capacity in PrepareForInsertion.
        {
            let mut v: ZoneVector<NotAssignable> = {
                rt::temp!(t_11, [NotAssignable; 5]);
                let a_12 = t_11.p() as *mut NotAssignable;
                NotAssignable::ctor(a_12, 1);
                NotAssignable::ctor(a_12.add(1), 2);
                NotAssignable::ctor(a_12.add(2), 3);
                NotAssignable::ctor(a_12.add(3), 4);
                NotAssignable::ctor(a_12.add(4), 5);
                ZoneVector::<NotAssignable>::new_initializer_list_NotAssignable(
                    initializer_list::<NotAssignable> { __begin_: t_11.live() as *const NotAssignable, __size_: 5 },
                    WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                        this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                    ),
                )
            };
            let _v_5 = rt::guard(&raw mut v);
            ZoneVector::<NotAssignable>::internal_reserve_usize_5f54c(&raw mut v, 10);
            {
                let mut src = rt::room!([NotAssignable; 2]);
                NotAssignable::ctor(&raw mut src as *mut NotAssignable, 11);
                NotAssignable::ctor((&raw mut src as *mut NotAssignable).add(1), 12);
                let _src_3 = rt::guard(&raw mut src);
                ZoneVector::<NotAssignable>::insert_5ac9(
                    &raw mut v,
                    ZoneVector::<NotAssignable>::at(&raw mut v, 2),
                    &raw mut src as *mut NotAssignable,
                    __Cr_end_T_28_6c3bd::<NotAssignable, 2>(&raw mut src),
                );
            }
            Self::CheckConsistency_NotAssignable(
                this,
                &raw mut v,
                initializer_list::<i32> {
                    __begin_: &[1i32, 2, 11, 12, 3, 4, 5] as *const [i32; 7] as *const i32,
                    __size_: 7,
                },
            );
        }
        LiveSet::<NotAssignable>::CheckEmpty(live_set_NotAssignable());
        // For good measure, test the edge case where we're inserting exactly
        // as many elements as we're moving.
        {
            let mut v: ZoneVector<NotAssignable> = {
                rt::temp!(t_13, [NotAssignable; 4]);
                let a_14 = t_13.p() as *mut NotAssignable;
                NotAssignable::ctor(a_14, 1);
                NotAssignable::ctor(a_14.add(1), 2);
                NotAssignable::ctor(a_14.add(2), 3);
                NotAssignable::ctor(a_14.add(3), 4);
                ZoneVector::<NotAssignable>::new_initializer_list_NotAssignable(
                    initializer_list::<NotAssignable> { __begin_: t_13.live() as *const NotAssignable, __size_: 4 },
                    WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                        this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                    ),
                )
            };
            let _v_6 = rt::guard(&raw mut v);
            ZoneVector::<NotAssignable>::internal_reserve_usize_5f54c(&raw mut v, 10);
            {
                let mut src = rt::room!([NotAssignable; 2]);
                NotAssignable::ctor(&raw mut src as *mut NotAssignable, 11);
                NotAssignable::ctor((&raw mut src as *mut NotAssignable).add(1), 12);
                let _src_4 = rt::guard(&raw mut src);
                ZoneVector::<NotAssignable>::insert_5ac9(
                    &raw mut v,
                    ZoneVector::<NotAssignable>::at(&raw mut v, 2),
                    &raw mut src as *mut NotAssignable,
                    __Cr_end_T_28_6c3bd::<NotAssignable, 2>(&raw mut src),
                );
            }
        }
    }

    #[inline]
    pub unsafe fn Insert_Trivial(this: *mut Self) {
        // Check that we can insert (by iterator) in the right positions.
        let mut v = ZoneVector::<Trivial>::new_T_Zone_ptr(
            initializer_list::<Trivial> {
                __begin_: &[Trivial::new(2), Trivial::new(4)] as *const [Trivial; 2] as *const Trivial,
                __size_: 2,
            },
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        {
            let mut src1: [Trivial; 1] = [Trivial::new(1)];
            let mut src3: [Trivial; 1] = [Trivial::new(3)];
            let mut src5: [Trivial; 1] = [Trivial::new(5)];
            ZoneVector::<Trivial>::internal_insert_T_T_T_332_debc1(
                &raw mut v,
                ZoneVector::<Trivial>::at(&raw mut v, 0),
                &raw mut src1 as *mut Trivial,
                __Cr_end_T_28_6c3bd::<Trivial, 1>(&raw mut src1),
            );
            ZoneVector::<Trivial>::internal_insert_T_T_T_332_debc1(
                &raw mut v,
                ZoneVector::<Trivial>::at(&raw mut v, 2),
                &raw mut src3 as *mut Trivial,
                __Cr_end_T_28_6c3bd::<Trivial, 1>(&raw mut src3),
            );
            ZoneVector::<Trivial>::internal_insert_T_T_T_332_debc1(
                &raw mut v,
                ZoneVector::<Trivial>::end(&raw mut v),
                &raw mut src5 as *mut Trivial,
                __Cr_end_T_28_6c3bd::<Trivial, 1>(&raw mut src5),
            );
        }
        Self::CheckConsistency_Trivial(
            this,
            &raw mut v,
            initializer_list::<i32> { __begin_: &[1i32, 2, 3, 4, 5] as *const [i32; 5] as *const i32, __size_: 5 },
        );
        // Check that we can insert (by count) in the right positions.
        let mut v = ZoneVector::<Trivial>::new_T_Zone_ptr(
            initializer_list::<Trivial> {
                __begin_: &[Trivial::new(2), Trivial::new(4)] as *const [Trivial; 2] as *const Trivial,
                __size_: 2,
            },
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        ZoneVector::<Trivial>::insert(&raw mut v, ZoneVector::<Trivial>::at(&raw mut v, 0), 1, &Trivial::new(1));
        ZoneVector::<Trivial>::insert(&raw mut v, ZoneVector::<Trivial>::at(&raw mut v, 2), 1, &Trivial::new(3));
        ZoneVector::<Trivial>::insert(&raw mut v, ZoneVector::<Trivial>::end(&raw mut v), 1, &Trivial::new(5));
        Self::CheckConsistency_Trivial(
            this,
            &raw mut v,
            initializer_list::<i32> { __begin_: &[1i32, 2, 3, 4, 5] as *const [i32; 5] as *const i32, __size_: 5 },
        );
        // Test the "insufficient capacity" case in PrepareForInsertion.
        let mut v = ZoneVector::<Trivial>::new(WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        ));
        let _cmp = CmpEQImpl_i32_usize(0, ZoneVector::<Trivial>::capacity(&raw const v));
        rt::check!(_cmp, V8_Fatal, c"0 == v.capacity()");
        ZoneVector::<Trivial>::insert(&raw mut v, ZoneVector::<Trivial>::begin(&raw mut v), 1, &Trivial::new(5));
        Self::CheckConsistency_Trivial(
            this,
            &raw mut v,
            initializer_list::<i32> { __begin_: &[5i32] as *const [i32; 1] as *const i32, __size_: 1 },
        );
        {
            let mut src: [Trivial; 4] = [Trivial::new(1), Trivial::new(2), Trivial::new(3), Trivial::new(4)];
            ZoneVector::<Trivial>::internal_insert_T_T_T_332_debc1(
                &raw mut v,
                ZoneVector::<Trivial>::begin(&raw mut v),
                &raw mut src as *mut Trivial,
                __Cr_end_T_28_6c3bd::<Trivial, 4>(&raw mut src),
            );
        }
        Self::CheckConsistency_Trivial(
            this,
            &raw mut v,
            initializer_list::<i32> { __begin_: &[1i32, 2, 3, 4, 5] as *const [i32; 5] as *const i32, __size_: 5 },
        );
        // Test "case 1" of sufficient capacity in PrepareForInsertion.
        let mut v = ZoneVector::<Trivial>::new_T_Zone_ptr(
            initializer_list::<Trivial> {
                __begin_: &[Trivial::new(1), Trivial::new(2), Trivial::new(3), Trivial::new(4), Trivial::new(5)]
                    as *const [Trivial; 5] as *const Trivial,
                __size_: 5,
            },
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        ZoneVector::<Trivial>::internal_reserve_usize_5e1d3(&raw mut v, 10);
        let _cmp = CmpEQImpl_i32_usize(10, ZoneVector::<Trivial>::capacity(&raw const v));
        rt::check!(_cmp, V8_Fatal, c"10 == v.capacity()");
        Self::CheckConsistency_Trivial(
            this,
            &raw mut v,
            initializer_list::<i32> { __begin_: &[1i32, 2, 3, 4, 5] as *const [i32; 5] as *const i32, __size_: 5 },
        );
        {
            let mut src: [Trivial; 4] = [Trivial::new(11), Trivial::new(12), Trivial::new(13), Trivial::new(14)];
            ZoneVector::<Trivial>::internal_insert_T_T_T_332_debc1(
                &raw mut v,
                ZoneVector::<Trivial>::at(&raw mut v, 3),
                &raw mut src as *mut Trivial,
                __Cr_end_T_28_6c3bd::<Trivial, 4>(&raw mut src),
            );
        }
        Self::CheckConsistency_Trivial(
            this,
            &raw mut v,
            initializer_list::<i32> {
                __begin_: &[1i32, 2, 3, 11, 12, 13, 14, 4, 5] as *const [i32; 9] as *const i32,
                __size_: 9,
            },
        );
        // Test "case 2" of sufficient capacity in PrepareForInsertion.
        let mut v = ZoneVector::<Trivial>::new_T_Zone_ptr(
            initializer_list::<Trivial> {
                __begin_: &[Trivial::new(1), Trivial::new(2), Trivial::new(3), Trivial::new(4), Trivial::new(5)]
                    as *const [Trivial; 5] as *const Trivial,
                __size_: 5,
            },
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        ZoneVector::<Trivial>::internal_reserve_usize_5e1d3(&raw mut v, 10);
        {
            let mut src: [Trivial; 2] = [Trivial::new(11), Trivial::new(12)];
            ZoneVector::<Trivial>::internal_insert_T_T_T_332_debc1(
                &raw mut v,
                ZoneVector::<Trivial>::at(&raw mut v, 2),
                &raw mut src as *mut Trivial,
                __Cr_end_T_28_6c3bd::<Trivial, 2>(&raw mut src),
            );
        }
        Self::CheckConsistency_Trivial(
            this,
            &raw mut v,
            initializer_list::<i32> {
                __begin_: &[1i32, 2, 11, 12, 3, 4, 5] as *const [i32; 7] as *const i32,
                __size_: 7,
            },
        );
        LiveSet_Trivial::CheckEmpty(live_set_Trivial());
        // For good measure, test the edge case where we're inserting exactly
        // as many elements as we're moving.
        let mut v = ZoneVector::<Trivial>::new_T_Zone_ptr(
            initializer_list::<Trivial> {
                __begin_: &[Trivial::new(1), Trivial::new(2), Trivial::new(3), Trivial::new(4)] as *const [Trivial; 4]
                    as *const Trivial,
                __size_: 4,
            },
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        ZoneVector::<Trivial>::internal_reserve_usize_5e1d3(&raw mut v, 10);
        let mut src: [Trivial; 2] = [Trivial::new(11), Trivial::new(12)];
        ZoneVector::<Trivial>::internal_insert_T_T_T_332_debc1(
            &raw mut v,
            ZoneVector::<Trivial>::at(&raw mut v, 2),
            &raw mut src as *mut Trivial,
            __Cr_end_T_28_6c3bd::<Trivial, 2>(&raw mut src),
        );
    }

    #[inline]
    pub unsafe fn Erase_CopyAssignable(this: *mut Self) {
        // Erase one element.
        {
            let mut v: ZoneVector<CopyAssignable> = {
                rt::temp!(t_1, [CopyAssignable; 3]);
                let a_2 = t_1.p() as *mut CopyAssignable;
                CopyAssignable::ctor(a_2, 1);
                CopyAssignable::ctor(a_2.add(1), 2);
                CopyAssignable::ctor(a_2.add(2), 3);
                ZoneVector::<CopyAssignable>::new_initializer_list_CopyAssignable(
                    initializer_list::<CopyAssignable> { __begin_: t_1.live() as *const CopyAssignable, __size_: 3 },
                    WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                        this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                    ),
                )
            };
            let _v = rt::guard(&raw mut v);
            ZoneVector::<CopyAssignable>::erase_CopyAssignable_ptr(
                &raw mut v,
                ZoneVector::<CopyAssignable>::at(&raw mut v, 1),
            );
            Self::CheckConsistency_CopyAssignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin_: &[1i32, 3] as *const [i32; 2] as *const i32, __size_: 2 },
            );
        }
        // Erase a range.
        {
            let mut v: ZoneVector<CopyAssignable> = {
                rt::temp!(t_3, [CopyAssignable; 4]);
                let a_4 = t_3.p() as *mut CopyAssignable;
                CopyAssignable::ctor(a_4, 1);
                CopyAssignable::ctor(a_4.add(1), 2);
                CopyAssignable::ctor(a_4.add(2), 3);
                CopyAssignable::ctor(a_4.add(3), 4);
                ZoneVector::<CopyAssignable>::new_initializer_list_CopyAssignable(
                    initializer_list::<CopyAssignable> { __begin_: t_3.live() as *const CopyAssignable, __size_: 4 },
                    WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                        this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                    ),
                )
            };
            let _v_2 = rt::guard(&raw mut v);
            ZoneVector::<CopyAssignable>::erase_CopyAssignable_ptr_CopyAssignable_ptr(
                &raw mut v,
                ZoneVector::<CopyAssignable>::at(&raw mut v, 1),
                ZoneVector::<CopyAssignable>::at(&raw mut v, 3),
            );
            Self::CheckConsistency_CopyAssignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin_: &[1i32, 4] as *const [i32; 2] as *const i32, __size_: 2 },
            );
        }
        // Erase first element.
        {
            let mut v: ZoneVector<CopyAssignable> = {
                rt::temp!(t_5, [CopyAssignable; 3]);
                let a_6 = t_5.p() as *mut CopyAssignable;
                CopyAssignable::ctor(a_6, 1);
                CopyAssignable::ctor(a_6.add(1), 2);
                CopyAssignable::ctor(a_6.add(2), 3);
                ZoneVector::<CopyAssignable>::new_initializer_list_CopyAssignable(
                    initializer_list::<CopyAssignable> { __begin_: t_5.live() as *const CopyAssignable, __size_: 3 },
                    WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                        this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                    ),
                )
            };
            let _v_3 = rt::guard(&raw mut v);
            ZoneVector::<CopyAssignable>::erase_CopyAssignable_ptr(
                &raw mut v,
                ZoneVector::<CopyAssignable>::begin(&raw mut v),
            );
            Self::CheckConsistency_CopyAssignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin_: &[2i32, 3] as *const [i32; 2] as *const i32, __size_: 2 },
            );
        }
        // Erase last element.
        {
            let mut v: ZoneVector<CopyAssignable> = {
                rt::temp!(t_7, [CopyAssignable; 3]);
                let a_8 = t_7.p() as *mut CopyAssignable;
                CopyAssignable::ctor(a_8, 1);
                CopyAssignable::ctor(a_8.add(1), 2);
                CopyAssignable::ctor(a_8.add(2), 3);
                ZoneVector::<CopyAssignable>::new_initializer_list_CopyAssignable(
                    initializer_list::<CopyAssignable> { __begin_: t_7.live() as *const CopyAssignable, __size_: 3 },
                    WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                        this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                    ),
                )
            };
            let _v_4 = rt::guard(&raw mut v);
            ZoneVector::<CopyAssignable>::erase_CopyAssignable_ptr(
                &raw mut v,
                ZoneVector::<CopyAssignable>::at(&raw mut v, 2),
            );
            Self::CheckConsistency_CopyAssignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin_: &[1i32, 2] as *const [i32; 2] as *const i32, __size_: 2 },
            );
        }
        // Erase nothing (empty range).
        {
            let mut v: ZoneVector<CopyAssignable> = {
                rt::temp!(t_9, [CopyAssignable; 3]);
                let a_10 = t_9.p() as *mut CopyAssignable;
                CopyAssignable::ctor(a_10, 1);
                CopyAssignable::ctor(a_10.add(1), 2);
                CopyAssignable::ctor(a_10.add(2), 3);
                ZoneVector::<CopyAssignable>::new_initializer_list_CopyAssignable(
                    initializer_list::<CopyAssignable> { __begin_: t_9.live() as *const CopyAssignable, __size_: 3 },
                    WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                        this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                    ),
                )
            };
            let _v_5 = rt::guard(&raw mut v);
            ZoneVector::<CopyAssignable>::erase_CopyAssignable_ptr_CopyAssignable_ptr(
                &raw mut v,
                ZoneVector::<CopyAssignable>::begin(&raw mut v),
                ZoneVector::<CopyAssignable>::begin(&raw mut v),
            );
            Self::CheckConsistency_CopyAssignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin_: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size_: 3 },
            );
            ZoneVector::<CopyAssignable>::erase_CopyAssignable_ptr_CopyAssignable_ptr(
                &raw mut v,
                ZoneVector::<CopyAssignable>::at(&raw mut v, 1),
                ZoneVector::<CopyAssignable>::at(&raw mut v, 1),
            );
            Self::CheckConsistency_CopyAssignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin_: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size_: 3 },
            );
            ZoneVector::<CopyAssignable>::erase_CopyAssignable_ptr_CopyAssignable_ptr(
                &raw mut v,
                ZoneVector::<CopyAssignable>::end(&raw mut v),
                ZoneVector::<CopyAssignable>::end(&raw mut v),
            );
            Self::CheckConsistency_CopyAssignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin_: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size_: 3 },
            );
        }
        LiveSet::<CopyAssignable>::CheckEmpty(live_set_CopyAssignable());
    }

    #[inline]
    pub unsafe fn Erase_MoveAssignable(this: *mut Self) {
        // Erase one element.
        {
            let mut v: ZoneVector<MoveAssignable> = {
                rt::temp!(t_1, [MoveAssignable; 3]);
                let a_2 = t_1.p() as *mut MoveAssignable;
                MoveAssignable::ctor(a_2, 1);
                MoveAssignable::ctor(a_2.add(1), 2);
                MoveAssignable::ctor(a_2.add(2), 3);
                ZoneVector::<MoveAssignable>::new_initializer_list_MoveAssignable(
                    initializer_list::<MoveAssignable> { __begin_: t_1.live() as *const MoveAssignable, __size_: 3 },
                    WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                        this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                    ),
                )
            };
            let _v = rt::guard(&raw mut v);
            ZoneVector::<MoveAssignable>::erase_MoveAssignable_ptr(
                &raw mut v,
                ZoneVector::<MoveAssignable>::at(&raw mut v, 1),
            );
            Self::CheckConsistency_MoveAssignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin_: &[1i32, 3] as *const [i32; 2] as *const i32, __size_: 2 },
            );
        }
        // Erase a range.
        {
            let mut v: ZoneVector<MoveAssignable> = {
                rt::temp!(t_3, [MoveAssignable; 4]);
                let a_4 = t_3.p() as *mut MoveAssignable;
                MoveAssignable::ctor(a_4, 1);
                MoveAssignable::ctor(a_4.add(1), 2);
                MoveAssignable::ctor(a_4.add(2), 3);
                MoveAssignable::ctor(a_4.add(3), 4);
                ZoneVector::<MoveAssignable>::new_initializer_list_MoveAssignable(
                    initializer_list::<MoveAssignable> { __begin_: t_3.live() as *const MoveAssignable, __size_: 4 },
                    WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                        this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                    ),
                )
            };
            let _v_2 = rt::guard(&raw mut v);
            ZoneVector::<MoveAssignable>::erase_MoveAssignable_ptr_MoveAssignable_ptr(
                &raw mut v,
                ZoneVector::<MoveAssignable>::at(&raw mut v, 1),
                ZoneVector::<MoveAssignable>::at(&raw mut v, 3),
            );
            Self::CheckConsistency_MoveAssignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin_: &[1i32, 4] as *const [i32; 2] as *const i32, __size_: 2 },
            );
        }
        // Erase first element.
        {
            let mut v: ZoneVector<MoveAssignable> = {
                rt::temp!(t_5, [MoveAssignable; 3]);
                let a_6 = t_5.p() as *mut MoveAssignable;
                MoveAssignable::ctor(a_6, 1);
                MoveAssignable::ctor(a_6.add(1), 2);
                MoveAssignable::ctor(a_6.add(2), 3);
                ZoneVector::<MoveAssignable>::new_initializer_list_MoveAssignable(
                    initializer_list::<MoveAssignable> { __begin_: t_5.live() as *const MoveAssignable, __size_: 3 },
                    WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                        this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                    ),
                )
            };
            let _v_3 = rt::guard(&raw mut v);
            ZoneVector::<MoveAssignable>::erase_MoveAssignable_ptr(
                &raw mut v,
                ZoneVector::<MoveAssignable>::begin(&raw mut v),
            );
            Self::CheckConsistency_MoveAssignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin_: &[2i32, 3] as *const [i32; 2] as *const i32, __size_: 2 },
            );
        }
        // Erase last element.
        {
            let mut v: ZoneVector<MoveAssignable> = {
                rt::temp!(t_7, [MoveAssignable; 3]);
                let a_8 = t_7.p() as *mut MoveAssignable;
                MoveAssignable::ctor(a_8, 1);
                MoveAssignable::ctor(a_8.add(1), 2);
                MoveAssignable::ctor(a_8.add(2), 3);
                ZoneVector::<MoveAssignable>::new_initializer_list_MoveAssignable(
                    initializer_list::<MoveAssignable> { __begin_: t_7.live() as *const MoveAssignable, __size_: 3 },
                    WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                        this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                    ),
                )
            };
            let _v_4 = rt::guard(&raw mut v);
            ZoneVector::<MoveAssignable>::erase_MoveAssignable_ptr(
                &raw mut v,
                ZoneVector::<MoveAssignable>::at(&raw mut v, 2),
            );
            Self::CheckConsistency_MoveAssignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin_: &[1i32, 2] as *const [i32; 2] as *const i32, __size_: 2 },
            );
        }
        // Erase nothing (empty range).
        {
            let mut v: ZoneVector<MoveAssignable> = {
                rt::temp!(t_9, [MoveAssignable; 3]);
                let a_10 = t_9.p() as *mut MoveAssignable;
                MoveAssignable::ctor(a_10, 1);
                MoveAssignable::ctor(a_10.add(1), 2);
                MoveAssignable::ctor(a_10.add(2), 3);
                ZoneVector::<MoveAssignable>::new_initializer_list_MoveAssignable(
                    initializer_list::<MoveAssignable> { __begin_: t_9.live() as *const MoveAssignable, __size_: 3 },
                    WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                        this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                    ),
                )
            };
            let _v_5 = rt::guard(&raw mut v);
            ZoneVector::<MoveAssignable>::erase_MoveAssignable_ptr_MoveAssignable_ptr(
                &raw mut v,
                ZoneVector::<MoveAssignable>::begin(&raw mut v),
                ZoneVector::<MoveAssignable>::begin(&raw mut v),
            );
            Self::CheckConsistency_MoveAssignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin_: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size_: 3 },
            );
            ZoneVector::<MoveAssignable>::erase_MoveAssignable_ptr_MoveAssignable_ptr(
                &raw mut v,
                ZoneVector::<MoveAssignable>::at(&raw mut v, 1),
                ZoneVector::<MoveAssignable>::at(&raw mut v, 1),
            );
            Self::CheckConsistency_MoveAssignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin_: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size_: 3 },
            );
            ZoneVector::<MoveAssignable>::erase_MoveAssignable_ptr_MoveAssignable_ptr(
                &raw mut v,
                ZoneVector::<MoveAssignable>::end(&raw mut v),
                ZoneVector::<MoveAssignable>::end(&raw mut v),
            );
            Self::CheckConsistency_MoveAssignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin_: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size_: 3 },
            );
        }
        LiveSet::<MoveAssignable>::CheckEmpty(live_set_MoveAssignable());
    }

    #[inline]
    pub unsafe fn Erase_NotAssignable(this: *mut Self) {
        // Erase one element.
        {
            let mut v: ZoneVector<NotAssignable> = {
                rt::temp!(t_1, [NotAssignable; 3]);
                let a_2 = t_1.p() as *mut NotAssignable;
                NotAssignable::ctor(a_2, 1);
                NotAssignable::ctor(a_2.add(1), 2);
                NotAssignable::ctor(a_2.add(2), 3);
                ZoneVector::<NotAssignable>::new_initializer_list_NotAssignable(
                    initializer_list::<NotAssignable> { __begin_: t_1.live() as *const NotAssignable, __size_: 3 },
                    WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                        this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                    ),
                )
            };
            let _v = rt::guard(&raw mut v);
            ZoneVector::<NotAssignable>::erase_NotAssignable_ptr(
                &raw mut v,
                ZoneVector::<NotAssignable>::at(&raw mut v, 1),
            );
            Self::CheckConsistency_NotAssignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin_: &[1i32, 3] as *const [i32; 2] as *const i32, __size_: 2 },
            );
        }
        // Erase a range.
        {
            let mut v: ZoneVector<NotAssignable> = {
                rt::temp!(t_3, [NotAssignable; 4]);
                let a_4 = t_3.p() as *mut NotAssignable;
                NotAssignable::ctor(a_4, 1);
                NotAssignable::ctor(a_4.add(1), 2);
                NotAssignable::ctor(a_4.add(2), 3);
                NotAssignable::ctor(a_4.add(3), 4);
                ZoneVector::<NotAssignable>::new_initializer_list_NotAssignable(
                    initializer_list::<NotAssignable> { __begin_: t_3.live() as *const NotAssignable, __size_: 4 },
                    WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                        this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                    ),
                )
            };
            let _v_2 = rt::guard(&raw mut v);
            ZoneVector::<NotAssignable>::erase_NotAssignable_ptr_NotAssignable_ptr(
                &raw mut v,
                ZoneVector::<NotAssignable>::at(&raw mut v, 1),
                ZoneVector::<NotAssignable>::at(&raw mut v, 3),
            );
            Self::CheckConsistency_NotAssignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin_: &[1i32, 4] as *const [i32; 2] as *const i32, __size_: 2 },
            );
        }
        // Erase first element.
        {
            let mut v: ZoneVector<NotAssignable> = {
                rt::temp!(t_5, [NotAssignable; 3]);
                let a_6 = t_5.p() as *mut NotAssignable;
                NotAssignable::ctor(a_6, 1);
                NotAssignable::ctor(a_6.add(1), 2);
                NotAssignable::ctor(a_6.add(2), 3);
                ZoneVector::<NotAssignable>::new_initializer_list_NotAssignable(
                    initializer_list::<NotAssignable> { __begin_: t_5.live() as *const NotAssignable, __size_: 3 },
                    WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                        this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                    ),
                )
            };
            let _v_3 = rt::guard(&raw mut v);
            ZoneVector::<NotAssignable>::erase_NotAssignable_ptr(
                &raw mut v,
                ZoneVector::<NotAssignable>::begin(&raw mut v),
            );
            Self::CheckConsistency_NotAssignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin_: &[2i32, 3] as *const [i32; 2] as *const i32, __size_: 2 },
            );
        }
        // Erase last element.
        {
            let mut v: ZoneVector<NotAssignable> = {
                rt::temp!(t_7, [NotAssignable; 3]);
                let a_8 = t_7.p() as *mut NotAssignable;
                NotAssignable::ctor(a_8, 1);
                NotAssignable::ctor(a_8.add(1), 2);
                NotAssignable::ctor(a_8.add(2), 3);
                ZoneVector::<NotAssignable>::new_initializer_list_NotAssignable(
                    initializer_list::<NotAssignable> { __begin_: t_7.live() as *const NotAssignable, __size_: 3 },
                    WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                        this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                    ),
                )
            };
            let _v_4 = rt::guard(&raw mut v);
            ZoneVector::<NotAssignable>::erase_NotAssignable_ptr(
                &raw mut v,
                ZoneVector::<NotAssignable>::at(&raw mut v, 2),
            );
            Self::CheckConsistency_NotAssignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin_: &[1i32, 2] as *const [i32; 2] as *const i32, __size_: 2 },
            );
        }
        // Erase nothing (empty range).
        {
            let mut v: ZoneVector<NotAssignable> = {
                rt::temp!(t_9, [NotAssignable; 3]);
                let a_10 = t_9.p() as *mut NotAssignable;
                NotAssignable::ctor(a_10, 1);
                NotAssignable::ctor(a_10.add(1), 2);
                NotAssignable::ctor(a_10.add(2), 3);
                ZoneVector::<NotAssignable>::new_initializer_list_NotAssignable(
                    initializer_list::<NotAssignable> { __begin_: t_9.live() as *const NotAssignable, __size_: 3 },
                    WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                        this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                    ),
                )
            };
            let _v_5 = rt::guard(&raw mut v);
            ZoneVector::<NotAssignable>::erase_NotAssignable_ptr_NotAssignable_ptr(
                &raw mut v,
                ZoneVector::<NotAssignable>::begin(&raw mut v),
                ZoneVector::<NotAssignable>::begin(&raw mut v),
            );
            Self::CheckConsistency_NotAssignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin_: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size_: 3 },
            );
            ZoneVector::<NotAssignable>::erase_NotAssignable_ptr_NotAssignable_ptr(
                &raw mut v,
                ZoneVector::<NotAssignable>::at(&raw mut v, 1),
                ZoneVector::<NotAssignable>::at(&raw mut v, 1),
            );
            Self::CheckConsistency_NotAssignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin_: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size_: 3 },
            );
            ZoneVector::<NotAssignable>::erase_NotAssignable_ptr_NotAssignable_ptr(
                &raw mut v,
                ZoneVector::<NotAssignable>::end(&raw mut v),
                ZoneVector::<NotAssignable>::end(&raw mut v),
            );
            Self::CheckConsistency_NotAssignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin_: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size_: 3 },
            );
        }
        LiveSet::<NotAssignable>::CheckEmpty(live_set_NotAssignable());
    }

    #[inline]
    pub unsafe fn Erase_Trivial(this: *mut Self) {
        // Erase one element.
        let mut v = ZoneVector::<Trivial>::new_T_Zone_ptr(
            initializer_list::<Trivial> {
                __begin_: &[Trivial::new(1), Trivial::new(2), Trivial::new(3)] as *const [Trivial; 3] as *const Trivial,
                __size_: 3,
            },
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        ZoneVector::<Trivial>::erase(&raw mut v, ZoneVector::<Trivial>::at(&raw mut v, 1));
        Self::CheckConsistency_Trivial(
            this,
            &raw mut v,
            initializer_list::<i32> { __begin_: &[1i32, 3] as *const [i32; 2] as *const i32, __size_: 2 },
        );
        // Erase a range.
        let mut v = ZoneVector::<Trivial>::new_T_Zone_ptr(
            initializer_list::<Trivial> {
                __begin_: &[Trivial::new(1), Trivial::new(2), Trivial::new(3), Trivial::new(4)] as *const [Trivial; 4]
                    as *const Trivial,
                __size_: 4,
            },
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        ZoneVector::<Trivial>::erase_T(
            &raw mut v,
            ZoneVector::<Trivial>::at(&raw mut v, 1),
            ZoneVector::<Trivial>::at(&raw mut v, 3),
        );
        Self::CheckConsistency_Trivial(
            this,
            &raw mut v,
            initializer_list::<i32> { __begin_: &[1i32, 4] as *const [i32; 2] as *const i32, __size_: 2 },
        );
        // Erase first element.
        let mut v = ZoneVector::<Trivial>::new_T_Zone_ptr(
            initializer_list::<Trivial> {
                __begin_: &[Trivial::new(1), Trivial::new(2), Trivial::new(3)] as *const [Trivial; 3] as *const Trivial,
                __size_: 3,
            },
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        ZoneVector::<Trivial>::erase(&raw mut v, ZoneVector::<Trivial>::begin(&raw mut v));
        Self::CheckConsistency_Trivial(
            this,
            &raw mut v,
            initializer_list::<i32> { __begin_: &[2i32, 3] as *const [i32; 2] as *const i32, __size_: 2 },
        );
        // Erase last element.
        let mut v = ZoneVector::<Trivial>::new_T_Zone_ptr(
            initializer_list::<Trivial> {
                __begin_: &[Trivial::new(1), Trivial::new(2), Trivial::new(3)] as *const [Trivial; 3] as *const Trivial,
                __size_: 3,
            },
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        ZoneVector::<Trivial>::erase(&raw mut v, ZoneVector::<Trivial>::at(&raw mut v, 2));
        Self::CheckConsistency_Trivial(
            this,
            &raw mut v,
            initializer_list::<i32> { __begin_: &[1i32, 2] as *const [i32; 2] as *const i32, __size_: 2 },
        );
        // Erase nothing (empty range).
        let mut v = ZoneVector::<Trivial>::new_T_Zone_ptr(
            initializer_list::<Trivial> {
                __begin_: &[Trivial::new(1), Trivial::new(2), Trivial::new(3)] as *const [Trivial; 3] as *const Trivial,
                __size_: 3,
            },
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        ZoneVector::<Trivial>::erase_T(
            &raw mut v,
            ZoneVector::<Trivial>::begin(&raw mut v),
            ZoneVector::<Trivial>::begin(&raw mut v),
        );
        Self::CheckConsistency_Trivial(
            this,
            &raw mut v,
            initializer_list::<i32> { __begin_: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size_: 3 },
        );
        ZoneVector::<Trivial>::erase_T(
            &raw mut v,
            ZoneVector::<Trivial>::at(&raw mut v, 1),
            ZoneVector::<Trivial>::at(&raw mut v, 1),
        );
        Self::CheckConsistency_Trivial(
            this,
            &raw mut v,
            initializer_list::<i32> { __begin_: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size_: 3 },
        );
        ZoneVector::<Trivial>::erase_T(
            &raw mut v,
            ZoneVector::<Trivial>::end(&raw mut v),
            ZoneVector::<Trivial>::end(&raw mut v),
        );
        Self::CheckConsistency_Trivial(
            this,
            &raw mut v,
            initializer_list::<i32> { __begin_: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size_: 3 },
        );
        LiveSet_Trivial::CheckEmpty(live_set_Trivial());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneVectorTest_Basic_Test {
    pub base: ZoneVectorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneVectorTest_Basic_Test_vtable {
    pub destroy: unsafe fn(*mut ZoneVectorTest_Basic_Test),
    pub delete: unsafe fn(*mut ZoneVectorTest_Basic_Test),
    pub SetUp: unsafe fn(*mut ZoneVectorTest_Basic_Test),
    pub TearDown: unsafe fn(*mut ZoneVectorTest_Basic_Test),
    pub TestBody: unsafe fn(*mut ZoneVectorTest_Basic_Test),
    pub Setup: unsafe fn(*mut ZoneVectorTest_Basic_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ZoneVectorTest_Basic_Test_VTABLE: rt::Const<(rt::VTable<ZoneVectorTest_Basic_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ZoneVectorTest_Basic_Test_vtable {
            destroy: ZoneVectorTest_Basic_Test::dtor,
            delete: |p0| unsafe {
                ZoneVectorTest_Basic_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: ZoneVectorTest_Basic_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl ZoneVectorTest_Basic_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        ZoneVectorTest::Basic_Trivial(this as *mut ZoneVectorTest);
        ZoneVectorTest::Basic_CopyAssignable(this as *mut ZoneVectorTest);
        ZoneVectorTest::Basic_MoveAssignable(this as *mut ZoneVectorTest);
        ZoneVectorTest::Basic_NotAssignable(this as *mut ZoneVectorTest);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ZoneVectorTest::ctor(this as *mut ZoneVectorTest);
        *(this as *mut *const rt::Table) = &raw const ZoneVectorTest_Basic_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static ZoneVectorTest_Basic_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ZoneVectorTest_Basic_Test_test_info_() {
    *ZoneVectorTest_Basic_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6254);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ZoneVectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Basic".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/zone/zone-vector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    345,
                );
                t_2.live()
            },
            GetTypeId_ZoneVectorTest(),
            SuiteApiResolver::<ZoneVectorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/zone/zone-vector-unittest.cc".as_ptr(),
                345,
            ),
            SuiteApiResolver::<ZoneVectorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/zone/zone-vector-unittest.cc".as_ptr(),
                345,
            ),
            unique_ptr_6254::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ZoneVectorTest_Basic_Test>>(TestFactoryImpl::<
                    ZoneVectorTest_Basic_Test,
                >::internal_new_d8ef9(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ZoneVectorTest_Basic_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneVectorTest::dtor(this as *mut ZoneVectorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneVectorTest_Assign_Test {
    pub base: ZoneVectorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneVectorTest_Assign_Test_vtable {
    pub destroy: unsafe fn(*mut ZoneVectorTest_Assign_Test),
    pub delete: unsafe fn(*mut ZoneVectorTest_Assign_Test),
    pub SetUp: unsafe fn(*mut ZoneVectorTest_Assign_Test),
    pub TearDown: unsafe fn(*mut ZoneVectorTest_Assign_Test),
    pub TestBody: unsafe fn(*mut ZoneVectorTest_Assign_Test),
    pub Setup: unsafe fn(*mut ZoneVectorTest_Assign_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ZoneVectorTest_Assign_Test_VTABLE: rt::Const<(rt::VTable<ZoneVectorTest_Assign_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ZoneVectorTest_Assign_Test_vtable {
            destroy: ZoneVectorTest_Assign_Test::dtor,
            delete: |p0| unsafe {
                ZoneVectorTest_Assign_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: ZoneVectorTest_Assign_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl ZoneVectorTest_Assign_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        ZoneVectorTest::Assign_Trivial(this as *mut ZoneVectorTest);
        ZoneVectorTest::Assign_CopyAssignable(this as *mut ZoneVectorTest);
        ZoneVectorTest::Assign_MoveAssignable(this as *mut ZoneVectorTest);
        ZoneVectorTest::Assign_NotAssignable(this as *mut ZoneVectorTest);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ZoneVectorTest::ctor(this as *mut ZoneVectorTest);
        *(this as *mut *const rt::Table) = &raw const ZoneVectorTest_Assign_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static ZoneVectorTest_Assign_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ZoneVectorTest_Assign_Test_test_info_() {
    *ZoneVectorTest_Assign_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3734);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ZoneVectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Assign".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/zone/zone-vector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    352,
                );
                t_2.live()
            },
            GetTypeId_ZoneVectorTest(),
            SuiteApiResolver::<ZoneVectorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/zone/zone-vector-unittest.cc".as_ptr(),
                352,
            ),
            SuiteApiResolver::<ZoneVectorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/zone/zone-vector-unittest.cc".as_ptr(),
                352,
            ),
            unique_ptr_3734::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ZoneVectorTest_Assign_Test>>(TestFactoryImpl::<
                    ZoneVectorTest_Assign_Test,
                >::internal_new_4d2d2(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ZoneVectorTest_Assign_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneVectorTest::dtor(this as *mut ZoneVectorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneVectorTest_Insert_Test {
    pub base: ZoneVectorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneVectorTest_Insert_Test_vtable {
    pub destroy: unsafe fn(*mut ZoneVectorTest_Insert_Test),
    pub delete: unsafe fn(*mut ZoneVectorTest_Insert_Test),
    pub SetUp: unsafe fn(*mut ZoneVectorTest_Insert_Test),
    pub TearDown: unsafe fn(*mut ZoneVectorTest_Insert_Test),
    pub TestBody: unsafe fn(*mut ZoneVectorTest_Insert_Test),
    pub Setup: unsafe fn(*mut ZoneVectorTest_Insert_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ZoneVectorTest_Insert_Test_VTABLE: rt::Const<(rt::VTable<ZoneVectorTest_Insert_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ZoneVectorTest_Insert_Test_vtable {
            destroy: ZoneVectorTest_Insert_Test::dtor,
            delete: |p0| unsafe {
                ZoneVectorTest_Insert_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: ZoneVectorTest_Insert_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl ZoneVectorTest_Insert_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        ZoneVectorTest::Insert_Trivial(this as *mut ZoneVectorTest);
        ZoneVectorTest::Insert_CopyAssignable(this as *mut ZoneVectorTest);
        ZoneVectorTest::Insert_MoveAssignable(this as *mut ZoneVectorTest);
        ZoneVectorTest::Insert_NotAssignable(this as *mut ZoneVectorTest);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ZoneVectorTest::ctor(this as *mut ZoneVectorTest);
        *(this as *mut *const rt::Table) = &raw const ZoneVectorTest_Insert_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static ZoneVectorTest_Insert_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ZoneVectorTest_Insert_Test_test_info_() {
    *ZoneVectorTest_Insert_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_d519_ad519);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ZoneVectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Insert".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/zone/zone-vector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    359,
                );
                t_2.live()
            },
            GetTypeId_ZoneVectorTest(),
            SuiteApiResolver::<ZoneVectorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/zone/zone-vector-unittest.cc".as_ptr(),
                359,
            ),
            SuiteApiResolver::<ZoneVectorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/zone/zone-vector-unittest.cc".as_ptr(),
                359,
            ),
            __Cr_unique_ptr_d519_ad519::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ZoneVectorTest_Insert_Test>>(TestFactoryImpl::<
                    ZoneVectorTest_Insert_Test,
                >::internal_new_32317(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ZoneVectorTest_Insert_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneVectorTest::dtor(this as *mut ZoneVectorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneVectorTest_Erase_Test {
    pub base: ZoneVectorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneVectorTest_Erase_Test_vtable {
    pub destroy: unsafe fn(*mut ZoneVectorTest_Erase_Test),
    pub delete: unsafe fn(*mut ZoneVectorTest_Erase_Test),
    pub SetUp: unsafe fn(*mut ZoneVectorTest_Erase_Test),
    pub TearDown: unsafe fn(*mut ZoneVectorTest_Erase_Test),
    pub TestBody: unsafe fn(*mut ZoneVectorTest_Erase_Test),
    pub Setup: unsafe fn(*mut ZoneVectorTest_Erase_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ZoneVectorTest_Erase_Test_VTABLE: rt::Const<(rt::VTable<ZoneVectorTest_Erase_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ZoneVectorTest_Erase_Test_vtable {
            destroy: ZoneVectorTest_Erase_Test::dtor,
            delete: |p0| unsafe {
                ZoneVectorTest_Erase_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: ZoneVectorTest_Erase_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl ZoneVectorTest_Erase_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        ZoneVectorTest::Erase_Trivial(this as *mut ZoneVectorTest);
        ZoneVectorTest::Erase_CopyAssignable(this as *mut ZoneVectorTest);
        ZoneVectorTest::Erase_MoveAssignable(this as *mut ZoneVectorTest);
        ZoneVectorTest::Erase_NotAssignable(this as *mut ZoneVectorTest);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ZoneVectorTest::ctor(this as *mut ZoneVectorTest);
        *(this as *mut *const rt::Table) = &raw const ZoneVectorTest_Erase_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static ZoneVectorTest_Erase_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ZoneVectorTest_Erase_Test_test_info_() {
    *ZoneVectorTest_Erase_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8b1d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ZoneVectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Erase".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/zone/zone-vector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    366,
                );
                t_2.live()
            },
            GetTypeId_ZoneVectorTest(),
            SuiteApiResolver::<ZoneVectorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/zone/zone-vector-unittest.cc".as_ptr(),
                366,
            ),
            SuiteApiResolver::<ZoneVectorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/zone/zone-vector-unittest.cc".as_ptr(),
                366,
            ),
            unique_ptr_8b1d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ZoneVectorTest_Erase_Test>>(TestFactoryImpl::<
                    ZoneVectorTest_Erase_Test,
                >::internal_new_1131b(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ZoneVectorTest_Erase_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneVectorTest::dtor(this as *mut ZoneVectorTest); }
}
