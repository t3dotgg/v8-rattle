// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/zone/zone-vector-unittest.cc

use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::string;
use crate::src::base::logging::{CmpEQImpl_i32_i32, CmpEQImpl_i32_usize, CmpEQImpl_usize_usize, V8_Fatal};
use crate::src::copies::lib::initializer_list::initializer_list_i32;
use crate::test_::unittests::copies::lib::__iterator::access::{
    end_CopyAssignable_1, end_CopyAssignable_2, end_CopyAssignable_4, end_MoveAssignable_1, end_MoveAssignable_2,
    end_MoveAssignable_4, end_NotAssignable_1, end_NotAssignable_2, end_NotAssignable_4, end_Trivial_1, end_Trivial_2,
    end_Trivial_4,
};
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_d519_ad519, make_unique_1aa1, make_unique_a2df, make_unique_b996, make_unique_c00e,
    unique_ptr_3734, unique_ptr_6254, unique_ptr_8b1d,
};
use crate::test_::unittests::copies::lib::__optional::optional::{
    __optional_destruct_base_ZoneVector_CopyAssignable_0, __optional_destruct_base_ZoneVector_MoveAssignable_0,
    __optional_destruct_base_ZoneVector_NotAssignable_0, __optional_destruct_base_ZoneVector_Trivial_0,
    optional_ZoneVector_CopyAssignable, optional_ZoneVector_MoveAssignable, optional_ZoneVector_NotAssignable,
    optional_ZoneVector_Trivial,
};
use crate::test_::unittests::copies::lib::__tree::{
    op_ne___tree_const_iterator_62c7_ref, op_ne___tree_const_iterator_9ef8_ref, op_ne___tree_const_iterator_e4f5_ref,
};
use crate::test_::unittests::copies::lib::initializer_list::{
    initializer_list_CopyAssignable, initializer_list_MoveAssignable, initializer_list_NotAssignable,
    initializer_list_Trivial,
};
use crate::test_::unittests::copies::lib::set::{
    set_const_CopyAssignable_ptr, set_const_MoveAssignable_ptr, set_const_NotAssignable_ptr,
};
use crate::test_::unittests::copies::src::zone::zone_containers::{
    ZoneVector_CopyAssignable, ZoneVector_MoveAssignable, ZoneVector_NotAssignable, ZoneVector_Trivial,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_ZoneVectorTest, SuiteApiResolver_ZoneVectorTest,
};
use crate::test_::unittests::test_utils::TestWithZone;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveSet_CopyAssignable {
    pub set_: set_const_CopyAssignable_ptr,
}

impl rt::Destroy for LiveSet_CopyAssignable {
    #[inline(always)]
    unsafe fn destroy(this: *mut LiveSet_CopyAssignable) { LiveSet_CopyAssignable::dtor(this) }
}

impl LiveSet_CopyAssignable {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { set_const_CopyAssignable_ptr::ctor(&raw mut (*this).set_); }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { set_const_CopyAssignable_ptr::dtor(&raw mut (*this).set_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveSet_MoveAssignable {
    pub set_: set_const_MoveAssignable_ptr,
}

impl rt::Destroy for LiveSet_MoveAssignable {
    #[inline(always)]
    unsafe fn destroy(this: *mut LiveSet_MoveAssignable) { LiveSet_MoveAssignable::dtor(this) }
}

impl LiveSet_MoveAssignable {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { set_const_MoveAssignable_ptr::ctor(&raw mut (*this).set_); }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { set_const_MoveAssignable_ptr::dtor(&raw mut (*this).set_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveSet_NotAssignable {
    pub set_: set_const_NotAssignable_ptr,
}

impl rt::Destroy for LiveSet_NotAssignable {
    #[inline(always)]
    unsafe fn destroy(this: *mut LiveSet_NotAssignable) { LiveSet_NotAssignable::dtor(this) }
}

impl LiveSet_NotAssignable {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { set_const_NotAssignable_ptr::ctor(&raw mut (*this).set_); }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { set_const_NotAssignable_ptr::dtor(&raw mut (*this).set_); }
}

impl LiveSet_CopyAssignable {
    #[inline]
    pub unsafe fn Add(this: *mut Self, new_entry: *const CopyAssignable) {
        rt::check!(!Self::Contains(this, new_entry), V8_Fatal, c"!Contains(new_entry)");
        set_const_CopyAssignable_ptr::insert(&raw mut (*this).set_, &raw const new_entry);
    }
}

impl LiveSet_MoveAssignable {
    #[inline]
    pub unsafe fn Add(this: *mut Self, new_entry: *const MoveAssignable) {
        rt::check!(!Self::Contains(this, new_entry), V8_Fatal, c"!Contains(new_entry)");
        set_const_MoveAssignable_ptr::insert(&raw mut (*this).set_, &raw const new_entry);
    }
}

impl LiveSet_NotAssignable {
    #[inline]
    pub unsafe fn Add(this: *mut Self, new_entry: *const NotAssignable) {
        rt::check!(!Self::Contains(this, new_entry), V8_Fatal, c"!Contains(new_entry)");
        set_const_NotAssignable_ptr::insert(&raw mut (*this).set_, &raw const new_entry);
    }
}

impl LiveSet_CopyAssignable {
    #[inline]
    pub unsafe fn Remove(this: *mut Self, old_entry: *const CopyAssignable) {
        rt::check!(Self::Contains(this, old_entry), V8_Fatal, c"Contains(old_entry)");
        set_const_CopyAssignable_ptr::erase(&raw mut (*this).set_, &raw const old_entry);
    }
}

impl LiveSet_MoveAssignable {
    #[inline]
    pub unsafe fn Remove(this: *mut Self, old_entry: *const MoveAssignable) {
        rt::check!(Self::Contains(this, old_entry), V8_Fatal, c"Contains(old_entry)");
        set_const_MoveAssignable_ptr::erase(&raw mut (*this).set_, &raw const old_entry);
    }
}

impl LiveSet_NotAssignable {
    #[inline]
    pub unsafe fn Remove(this: *mut Self, old_entry: *const NotAssignable) {
        rt::check!(Self::Contains(this, old_entry), V8_Fatal, c"Contains(old_entry)");
        set_const_NotAssignable_ptr::erase(&raw mut (*this).set_, &raw const old_entry);
    }
}

impl LiveSet_CopyAssignable {
    #[inline]
    pub unsafe fn CheckContainsAll(this: *mut Self, vector: *mut ZoneVector_CopyAssignable) {
        let _cmp = CmpEQImpl_usize_usize(
            ZoneVector_CopyAssignable::size(vector),
            set_const_CopyAssignable_ptr::size(&raw const (*this).set_),
        );
        rt::check!(_cmp, V8_Fatal, c"vector.size() == set_.size()");
        let mut m = ZoneVector_CopyAssignable::begin(vector) as *const CopyAssignable;
        while m != ZoneVector_CopyAssignable::end(vector) as *const CopyAssignable {
            rt::check!(Self::Contains(this, m), V8_Fatal, c"Contains(m)");
            m = m.add(1);
        }
    }
}

impl LiveSet_MoveAssignable {
    #[inline]
    pub unsafe fn CheckContainsAll(this: *mut Self, vector: *mut ZoneVector_MoveAssignable) {
        let _cmp = CmpEQImpl_usize_usize(
            ZoneVector_MoveAssignable::size(vector),
            set_const_MoveAssignable_ptr::size(&raw const (*this).set_),
        );
        rt::check!(_cmp, V8_Fatal, c"vector.size() == set_.size()");
        let mut m = ZoneVector_MoveAssignable::begin(vector) as *const MoveAssignable;
        while m != ZoneVector_MoveAssignable::end(vector) as *const MoveAssignable {
            rt::check!(Self::Contains(this, m), V8_Fatal, c"Contains(m)");
            m = m.add(1);
        }
    }
}

impl LiveSet_NotAssignable {
    #[inline]
    pub unsafe fn CheckContainsAll(this: *mut Self, vector: *mut ZoneVector_NotAssignable) {
        let _cmp = CmpEQImpl_usize_usize(
            ZoneVector_NotAssignable::size(vector),
            set_const_NotAssignable_ptr::size(&raw const (*this).set_),
        );
        rt::check!(_cmp, V8_Fatal, c"vector.size() == set_.size()");
        let mut m = ZoneVector_NotAssignable::begin(vector) as *const NotAssignable;
        while m != ZoneVector_NotAssignable::end(vector) as *const NotAssignable {
            rt::check!(Self::Contains(this, m), V8_Fatal, c"Contains(m)");
            m = m.add(1);
        }
    }
}

impl LiveSet_CopyAssignable {
    #[inline]
    pub unsafe fn CheckEmpty(this: *mut Self) {
        let _cmp = CmpEQImpl_i32_usize(0, set_const_CopyAssignable_ptr::size(&raw const (*this).set_));
        rt::check!(_cmp, V8_Fatal, c"0 == set_.size()");
    }
}

impl LiveSet_MoveAssignable {
    #[inline]
    pub unsafe fn CheckEmpty(this: *mut Self) {
        let _cmp = CmpEQImpl_i32_usize(0, set_const_MoveAssignable_ptr::size(&raw const (*this).set_));
        rt::check!(_cmp, V8_Fatal, c"0 == set_.size()");
    }
}

impl LiveSet_NotAssignable {
    #[inline]
    pub unsafe fn CheckEmpty(this: *mut Self) {
        let _cmp = CmpEQImpl_i32_usize(0, set_const_NotAssignable_ptr::size(&raw const (*this).set_));
        rt::check!(_cmp, V8_Fatal, c"0 == set_.size()");
    }
}

impl LiveSet_CopyAssignable {
    #[inline]
    pub unsafe fn Contains(this: *mut Self, entry: *const CopyAssignable) -> bool {
        // std::set::contains is a C++20 extension.
        op_ne___tree_const_iterator_9ef8_ref(
            set_const_CopyAssignable_ptr::find(&raw mut (*this).set_, &raw const entry),
            set_const_CopyAssignable_ptr::end(&raw mut (*this).set_),
        )
    }
}

impl LiveSet_MoveAssignable {
    #[inline]
    pub unsafe fn Contains(this: *mut Self, entry: *const MoveAssignable) -> bool {
        // std::set::contains is a C++20 extension.
        op_ne___tree_const_iterator_e4f5_ref(
            set_const_MoveAssignable_ptr::find(&raw mut (*this).set_, &raw const entry),
            set_const_MoveAssignable_ptr::end(&raw mut (*this).set_),
        )
    }
}

impl LiveSet_NotAssignable {
    #[inline]
    pub unsafe fn Contains(this: *mut Self, entry: *const NotAssignable) -> bool {
        // std::set::contains is a C++20 extension.
        op_ne___tree_const_iterator_62c7_ref(
            set_const_NotAssignable_ptr::find(&raw mut (*this).set_, &raw const entry),
            set_const_NotAssignable_ptr::end(&raw mut (*this).set_),
        )
    }
}

pub unsafe fn live_set_CopyAssignable() -> *mut LiveSet_CopyAssignable {
    if live_set_CopyAssignable_static_live_set_guard.begin() {
        LiveSet_CopyAssignable::ctor(live_set_CopyAssignable_static_live_set.p());
        rt::at_exit(live_set_CopyAssignable_static_live_set.p());
        live_set_CopyAssignable_static_live_set_guard.end();
    }
    live_set_CopyAssignable_static_live_set.p()
}

pub unsafe fn live_set_MoveAssignable() -> *mut LiveSet_MoveAssignable {
    if live_set_MoveAssignable_static_live_set_guard.begin() {
        LiveSet_MoveAssignable::ctor(live_set_MoveAssignable_static_live_set.p());
        rt::at_exit(live_set_MoveAssignable_static_live_set.p());
        live_set_MoveAssignable_static_live_set_guard.end();
    }
    live_set_MoveAssignable_static_live_set.p()
}

pub unsafe fn live_set_NotAssignable() -> *mut LiveSet_NotAssignable {
    if live_set_NotAssignable_static_live_set_guard.begin() {
        LiveSet_NotAssignable::ctor(live_set_NotAssignable_static_live_set.p());
        rt::at_exit(live_set_NotAssignable_static_live_set.p());
        live_set_NotAssignable_static_live_set_guard.end();
    }
    live_set_NotAssignable_static_live_set.p()
}

pub unsafe fn live_set_Trivial() -> *mut LiveSet_Trivial { live_set_Trivial_static_live_set.p() }

pub static live_set_MoveAssignable_static_live_set: rt::Global<LiveSet_MoveAssignable> = rt::Global::zeroed();

pub static live_set_Trivial_static_live_set: rt::Global<LiveSet_Trivial> = rt::Global::zeroed();

pub static live_set_NotAssignable_static_live_set: rt::Global<LiveSet_NotAssignable> = rt::Global::zeroed();

pub static live_set_CopyAssignable_static_live_set: rt::Global<LiveSet_CopyAssignable> = rt::Global::zeroed();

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
    pub unsafe fn CheckContainsAll(this: *mut Self, p1: *mut ZoneVector_Trivial) {}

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
        LiveSet_CopyAssignable::Add(live_set_CopyAssignable(), this);
    }

    #[inline]
    pub unsafe fn ctor_CopyAssignable_ref(this: *mut Self, other: *const Self) {
        (*this).id_ = (*other).id_;
        LiveSet_CopyAssignable::Add(live_set_CopyAssignable(), this);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LiveSet_CopyAssignable::Remove(live_set_CopyAssignable(), this); }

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
        LiveSet_MoveAssignable::Add(live_set_MoveAssignable(), this);
    }

    #[inline]
    pub unsafe fn internal_ctor_MoveAssignable_ref_daaf0(this: *mut Self, other: *const Self) {
        (*this).id_ = (*other).id_;
        LiveSet_MoveAssignable::Add(live_set_MoveAssignable(), this);
    }

    #[inline]
    pub unsafe fn internal_ctor_MoveAssignable_ref_01c58(this: *mut Self, other: *mut Self) {
        (*this).id_ = (*other).id_;
        LiveSet_MoveAssignable::Add(live_set_MoveAssignable(), this);
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *mut Self) -> *mut Self {
        (*this).id_ = (*other).id_;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LiveSet_MoveAssignable::Remove(live_set_MoveAssignable(), this); }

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
        LiveSet_NotAssignable::Add(live_set_NotAssignable(), this);
    }

    #[inline]
    pub unsafe fn ctor_NotAssignable_ref(this: *mut Self, other: *const Self) {
        (*this).id_ = (*other).id_;
        LiveSet_NotAssignable::Add(live_set_NotAssignable(), this);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LiveSet_NotAssignable::Remove(live_set_NotAssignable(), this); }

    #[inline]
    pub unsafe fn id(this: *const Self) -> i32 { (*this).id_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneVectorTest {
    pub base: TestWithZone,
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
        TestWithZone::ctor(this as *mut TestWithZone);
        *(this as *mut *const rt::Table) = &raw const ZoneVectorTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithZone::dtor(this as *mut TestWithZone); }

    #[inline]
    pub unsafe fn CheckConsistency_CopyAssignable(
        this: *mut Self,
        vector: *mut ZoneVector_CopyAssignable,
        ids: initializer_list_i32,
    ) {
        LiveSet_CopyAssignable::CheckContainsAll(live_set_CopyAssignable(), vector);
        let _cmp = CmpEQImpl_usize_usize(ZoneVector_CopyAssignable::size(vector), ids.size());
        rt::check!(_cmp, V8_Fatal, c"vector.size() == ids.size()");
        let mut it: *const i32 = ids.begin();
        for i in 0..ids.size() {
            let _cmp = CmpEQImpl_i32_i32(*it, CopyAssignable::id(ZoneVector_CopyAssignable::op_index(vector, i)));
            it = it.add(1);
            rt::check!(_cmp, V8_Fatal, c"*it++ == vector[i].id()");
        }
    }

    #[inline]
    pub unsafe fn CheckConsistency_MoveAssignable(
        this: *mut Self,
        vector: *mut ZoneVector_MoveAssignable,
        ids: initializer_list_i32,
    ) {
        LiveSet_MoveAssignable::CheckContainsAll(live_set_MoveAssignable(), vector);
        let _cmp = CmpEQImpl_usize_usize(ZoneVector_MoveAssignable::size(vector), ids.size());
        rt::check!(_cmp, V8_Fatal, c"vector.size() == ids.size()");
        let mut it: *const i32 = ids.begin();
        for i in 0..ids.size() {
            let _cmp = CmpEQImpl_i32_i32(*it, MoveAssignable::id(ZoneVector_MoveAssignable::op_index(vector, i)));
            it = it.add(1);
            rt::check!(_cmp, V8_Fatal, c"*it++ == vector[i].id()");
        }
    }

    #[inline]
    pub unsafe fn CheckConsistency_NotAssignable(
        this: *mut Self,
        vector: *mut ZoneVector_NotAssignable,
        ids: initializer_list_i32,
    ) {
        LiveSet_NotAssignable::CheckContainsAll(live_set_NotAssignable(), vector);
        let _cmp = CmpEQImpl_usize_usize(ZoneVector_NotAssignable::size(vector), ids.size());
        rt::check!(_cmp, V8_Fatal, c"vector.size() == ids.size()");
        let mut it: *const i32 = ids.begin();
        for i in 0..ids.size() {
            let _cmp = CmpEQImpl_i32_i32(*it, NotAssignable::id(ZoneVector_NotAssignable::op_index(vector, i)));
            it = it.add(1);
            rt::check!(_cmp, V8_Fatal, c"*it++ == vector[i].id()");
        }
    }

    #[inline]
    pub unsafe fn CheckConsistency_Trivial(
        this: *mut Self,
        vector: *mut ZoneVector_Trivial,
        ids: initializer_list_i32,
    ) {
        LiveSet_Trivial::CheckContainsAll(live_set_Trivial(), vector);
        let _cmp = CmpEQImpl_usize_usize(ZoneVector_Trivial::size(vector), ids.size());
        rt::check!(_cmp, V8_Fatal, c"vector.size() == ids.size()");
        let mut it: *const i32 = ids.begin();
        for i in 0..ids.size() {
            let _cmp = CmpEQImpl_i32_i32(*it, (*ZoneVector_Trivial::op_index(vector, i)).id());
            it = it.add(1);
            rt::check!(_cmp, V8_Fatal, c"*it++ == vector[i].id()");
        }
    }

    #[inline]
    pub unsafe fn Basic_CopyAssignable(this: *mut Self) {
        {
            // Constructor with definition.
            let mut v: ZoneVector_CopyAssignable = {
                rt::temp!(t_1, CopyAssignable);
                CopyAssignable::ctor(t_1.p(), 1);
                ZoneVector_CopyAssignable::new_usize(1, t_1.live(), TestWithZone::zone(this as *mut TestWithZone))
            };
            let _v = rt::guard(&raw mut v);
            Self::CheckConsistency_CopyAssignable(
                this,
                &raw mut v,
                initializer_list_i32 { __begin_: &[1i32] as *const [i32; 1] as *const i32, __size_: 1 },
            );
        }
        LiveSet_CopyAssignable::CheckEmpty(live_set_CopyAssignable());
        {
            // Constructor with initializer list.
            let mut v: ZoneVector_CopyAssignable = {
                rt::temp!(t_2, [CopyAssignable; 3]);
                let a_3 = t_2.p() as *mut CopyAssignable;
                CopyAssignable::ctor(a_3, 1);
                CopyAssignable::ctor(a_3.add(1), 2);
                CopyAssignable::ctor(a_3.add(2), 3);
                ZoneVector_CopyAssignable::new_initializer_list_CopyAssignable(
                    initializer_list_CopyAssignable { __begin_: t_2.live() as *const CopyAssignable, __size_: 3 },
                    TestWithZone::zone(this as *mut TestWithZone),
                )
            };
            let _v_2 = rt::guard(&raw mut v);
            Self::CheckConsistency_CopyAssignable(
                this,
                &raw mut v,
                initializer_list_i32 { __begin_: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size_: 3 },
            );
        }
        LiveSet_CopyAssignable::CheckEmpty(live_set_CopyAssignable());
        {
            let mut v1 = optional_ZoneVector_CopyAssignable::new();
            let _v1 = rt::guard(&raw mut v1);
            {
                rt::temp!(t_4, [CopyAssignable; 3]);
                let a_5 = t_4.p() as *mut CopyAssignable;
                CopyAssignable::ctor(a_5, 1);
                CopyAssignable::ctor(a_5.add(1), 2);
                CopyAssignable::ctor(a_5.add(2), 3);
                optional_ZoneVector_CopyAssignable::emplace_CopyAssignable_Zone_ptr_0(
                    &raw mut v1,
                    initializer_list_CopyAssignable { __begin_: t_4.live() as *const CopyAssignable, __size_: 3 },
                    &mut TestWithZone::zone(this as *mut TestWithZone),
                )
            };
            Self::CheckConsistency_CopyAssignable(
                this,
                optional_ZoneVector_CopyAssignable::value(&raw mut v1),
                initializer_list_i32 { __begin_: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size_: 3 },
            );
            {
                // Copy assignment with growth.
                let mut v2 = rt::room!(ZoneVector_CopyAssignable);
                ZoneVector_CopyAssignable::internal_ctor_ZoneVector_CopyAssignable_ref_41915(
                    &raw mut v2,
                    optional_ZoneVector_CopyAssignable::value(&raw mut v1),
                );
                let _v2 = rt::guard(&raw mut v2);
                __optional_destruct_base_ZoneVector_CopyAssignable_0::reset(&raw mut v1.base.base.base.base.base.base);
                Self::CheckConsistency_CopyAssignable(
                    this,
                    &raw mut v2,
                    initializer_list_i32 { __begin_: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size_: 3 },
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
                    initializer_list_CopyAssignable { __begin_: t_6.live() as *const CopyAssignable, __size_: 3 },
                    &mut TestWithZone::zone(this as *mut TestWithZone),
                )
            };
            Self::CheckConsistency_CopyAssignable(
                this,
                optional_ZoneVector_CopyAssignable::value(&raw mut v1),
                initializer_list_i32 { __begin_: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size_: 3 },
            );
            // Copy assignment without growth.
            let mut v3: ZoneVector_CopyAssignable = {
                rt::temp!(t_8, [CopyAssignable; 3]);
                let a_9 = t_8.p() as *mut CopyAssignable;
                CopyAssignable::ctor(a_9, 4);
                CopyAssignable::ctor(a_9.add(1), 5);
                CopyAssignable::ctor(a_9.add(2), 6);
                ZoneVector_CopyAssignable::new_initializer_list_CopyAssignable(
                    initializer_list_CopyAssignable { __begin_: t_8.live() as *const CopyAssignable, __size_: 3 },
                    TestWithZone::zone(this as *mut TestWithZone),
                )
            };
            let _v3 = rt::guard(&raw mut v3);
            ZoneVector_CopyAssignable::internal_op_assign_ZoneVector_CopyAssignable_ref_29260(
                &raw mut v3,
                optional_ZoneVector_CopyAssignable::value(&raw mut v1),
            );
            __optional_destruct_base_ZoneVector_CopyAssignable_0::reset(&raw mut v1.base.base.base.base.base.base);
            Self::CheckConsistency_CopyAssignable(
                this,
                &raw mut v3,
                initializer_list_i32 { __begin_: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size_: 3 },
            );
            // Move assignment.
            {
                let mut v4 = rt::room!(ZoneVector_CopyAssignable);
                ZoneVector_CopyAssignable::internal_ctor_ZoneVector_CopyAssignable_ref_c078c(&raw mut v4, &raw mut v3);
                let _v4 = rt::guard(&raw mut v4);
                Self::CheckConsistency_CopyAssignable(
                    this,
                    &raw mut v4,
                    initializer_list_i32 { __begin_: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size_: 3 },
                );
            }
            Self::CheckConsistency_CopyAssignable(this, &raw mut v3, initializer_list_i32::new());
        }
        LiveSet_CopyAssignable::CheckEmpty(live_set_CopyAssignable());
    }

    #[inline]
    pub unsafe fn Basic_MoveAssignable(this: *mut Self) {
        {
            // Constructor with definition.
            let mut v: ZoneVector_MoveAssignable = {
                rt::temp!(t_1, MoveAssignable);
                MoveAssignable::ctor(t_1.p(), 1);
                ZoneVector_MoveAssignable::new_usize(1, t_1.live(), TestWithZone::zone(this as *mut TestWithZone))
            };
            let _v = rt::guard(&raw mut v);
            Self::CheckConsistency_MoveAssignable(
                this,
                &raw mut v,
                initializer_list_i32 { __begin_: &[1i32] as *const [i32; 1] as *const i32, __size_: 1 },
            );
        }
        LiveSet_MoveAssignable::CheckEmpty(live_set_MoveAssignable());
        {
            // Constructor with initializer list.
            let mut v: ZoneVector_MoveAssignable = {
                rt::temp!(t_2, [MoveAssignable; 3]);
                let a_3 = t_2.p() as *mut MoveAssignable;
                MoveAssignable::ctor(a_3, 1);
                MoveAssignable::ctor(a_3.add(1), 2);
                MoveAssignable::ctor(a_3.add(2), 3);
                ZoneVector_MoveAssignable::new_initializer_list_MoveAssignable(
                    initializer_list_MoveAssignable { __begin_: t_2.live() as *const MoveAssignable, __size_: 3 },
                    TestWithZone::zone(this as *mut TestWithZone),
                )
            };
            let _v_2 = rt::guard(&raw mut v);
            Self::CheckConsistency_MoveAssignable(
                this,
                &raw mut v,
                initializer_list_i32 { __begin_: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size_: 3 },
            );
        }
        LiveSet_MoveAssignable::CheckEmpty(live_set_MoveAssignable());
        {
            let mut v1 = optional_ZoneVector_MoveAssignable::new();
            let _v1 = rt::guard(&raw mut v1);
            {
                rt::temp!(t_4, [MoveAssignable; 3]);
                let a_5 = t_4.p() as *mut MoveAssignable;
                MoveAssignable::ctor(a_5, 1);
                MoveAssignable::ctor(a_5.add(1), 2);
                MoveAssignable::ctor(a_5.add(2), 3);
                optional_ZoneVector_MoveAssignable::emplace_MoveAssignable_Zone_ptr_0(
                    &raw mut v1,
                    initializer_list_MoveAssignable { __begin_: t_4.live() as *const MoveAssignable, __size_: 3 },
                    &mut TestWithZone::zone(this as *mut TestWithZone),
                )
            };
            Self::CheckConsistency_MoveAssignable(
                this,
                optional_ZoneVector_MoveAssignable::value(&raw mut v1),
                initializer_list_i32 { __begin_: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size_: 3 },
            );
            {
                // Copy assignment with growth.
                let mut v2 = rt::room!(ZoneVector_MoveAssignable);
                ZoneVector_MoveAssignable::internal_ctor_ZoneVector_MoveAssignable_ref_64e6d(
                    &raw mut v2,
                    optional_ZoneVector_MoveAssignable::value(&raw mut v1),
                );
                let _v2 = rt::guard(&raw mut v2);
                __optional_destruct_base_ZoneVector_MoveAssignable_0::reset(&raw mut v1.base.base.base.base.base.base);
                Self::CheckConsistency_MoveAssignable(
                    this,
                    &raw mut v2,
                    initializer_list_i32 { __begin_: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size_: 3 },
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
                    initializer_list_MoveAssignable { __begin_: t_6.live() as *const MoveAssignable, __size_: 3 },
                    &mut TestWithZone::zone(this as *mut TestWithZone),
                )
            };
            Self::CheckConsistency_MoveAssignable(
                this,
                optional_ZoneVector_MoveAssignable::value(&raw mut v1),
                initializer_list_i32 { __begin_: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size_: 3 },
            );
            // Copy assignment without growth.
            let mut v3: ZoneVector_MoveAssignable = {
                rt::temp!(t_8, [MoveAssignable; 3]);
                let a_9 = t_8.p() as *mut MoveAssignable;
                MoveAssignable::ctor(a_9, 4);
                MoveAssignable::ctor(a_9.add(1), 5);
                MoveAssignable::ctor(a_9.add(2), 6);
                ZoneVector_MoveAssignable::new_initializer_list_MoveAssignable(
                    initializer_list_MoveAssignable { __begin_: t_8.live() as *const MoveAssignable, __size_: 3 },
                    TestWithZone::zone(this as *mut TestWithZone),
                )
            };
            let _v3 = rt::guard(&raw mut v3);
            ZoneVector_MoveAssignable::internal_op_assign_ZoneVector_MoveAssignable_ref_d0bc3(
                &raw mut v3,
                optional_ZoneVector_MoveAssignable::value(&raw mut v1),
            );
            __optional_destruct_base_ZoneVector_MoveAssignable_0::reset(&raw mut v1.base.base.base.base.base.base);
            Self::CheckConsistency_MoveAssignable(
                this,
                &raw mut v3,
                initializer_list_i32 { __begin_: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size_: 3 },
            );
            // Move assignment.
            {
                let mut v4 = rt::room!(ZoneVector_MoveAssignable);
                ZoneVector_MoveAssignable::internal_ctor_ZoneVector_MoveAssignable_ref_74a36(&raw mut v4, &raw mut v3);
                let _v4 = rt::guard(&raw mut v4);
                Self::CheckConsistency_MoveAssignable(
                    this,
                    &raw mut v4,
                    initializer_list_i32 { __begin_: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size_: 3 },
                );
            }
            Self::CheckConsistency_MoveAssignable(this, &raw mut v3, initializer_list_i32::new());
        }
        LiveSet_MoveAssignable::CheckEmpty(live_set_MoveAssignable());
    }

    #[inline]
    pub unsafe fn Basic_NotAssignable(this: *mut Self) {
        {
            // Constructor with definition.
            let mut v: ZoneVector_NotAssignable = {
                rt::temp!(t_1, NotAssignable);
                NotAssignable::ctor(t_1.p(), 1);
                ZoneVector_NotAssignable::new_usize(1, t_1.live(), TestWithZone::zone(this as *mut TestWithZone))
            };
            let _v = rt::guard(&raw mut v);
            Self::CheckConsistency_NotAssignable(
                this,
                &raw mut v,
                initializer_list_i32 { __begin_: &[1i32] as *const [i32; 1] as *const i32, __size_: 1 },
            );
        }
        LiveSet_NotAssignable::CheckEmpty(live_set_NotAssignable());
        {
            // Constructor with initializer list.
            let mut v: ZoneVector_NotAssignable = {
                rt::temp!(t_2, [NotAssignable; 3]);
                let a_3 = t_2.p() as *mut NotAssignable;
                NotAssignable::ctor(a_3, 1);
                NotAssignable::ctor(a_3.add(1), 2);
                NotAssignable::ctor(a_3.add(2), 3);
                ZoneVector_NotAssignable::new_initializer_list_NotAssignable(
                    initializer_list_NotAssignable { __begin_: t_2.live() as *const NotAssignable, __size_: 3 },
                    TestWithZone::zone(this as *mut TestWithZone),
                )
            };
            let _v_2 = rt::guard(&raw mut v);
            Self::CheckConsistency_NotAssignable(
                this,
                &raw mut v,
                initializer_list_i32 { __begin_: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size_: 3 },
            );
        }
        LiveSet_NotAssignable::CheckEmpty(live_set_NotAssignable());
        {
            let mut v1 = optional_ZoneVector_NotAssignable::new();
            let _v1 = rt::guard(&raw mut v1);
            {
                rt::temp!(t_4, [NotAssignable; 3]);
                let a_5 = t_4.p() as *mut NotAssignable;
                NotAssignable::ctor(a_5, 1);
                NotAssignable::ctor(a_5.add(1), 2);
                NotAssignable::ctor(a_5.add(2), 3);
                optional_ZoneVector_NotAssignable::emplace_NotAssignable_Zone_ptr_0(
                    &raw mut v1,
                    initializer_list_NotAssignable { __begin_: t_4.live() as *const NotAssignable, __size_: 3 },
                    &mut TestWithZone::zone(this as *mut TestWithZone),
                )
            };
            Self::CheckConsistency_NotAssignable(
                this,
                optional_ZoneVector_NotAssignable::value(&raw mut v1),
                initializer_list_i32 { __begin_: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size_: 3 },
            );
            {
                // Copy assignment with growth.
                let mut v2 = rt::room!(ZoneVector_NotAssignable);
                ZoneVector_NotAssignable::internal_ctor_ZoneVector_NotAssignable_ref_3cd75(
                    &raw mut v2,
                    optional_ZoneVector_NotAssignable::value(&raw mut v1),
                );
                let _v2 = rt::guard(&raw mut v2);
                __optional_destruct_base_ZoneVector_NotAssignable_0::reset(&raw mut v1.base.base.base.base.base.base);
                Self::CheckConsistency_NotAssignable(
                    this,
                    &raw mut v2,
                    initializer_list_i32 { __begin_: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size_: 3 },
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
                    initializer_list_NotAssignable { __begin_: t_6.live() as *const NotAssignable, __size_: 3 },
                    &mut TestWithZone::zone(this as *mut TestWithZone),
                )
            };
            Self::CheckConsistency_NotAssignable(
                this,
                optional_ZoneVector_NotAssignable::value(&raw mut v1),
                initializer_list_i32 { __begin_: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size_: 3 },
            );
            // Copy assignment without growth.
            let mut v3: ZoneVector_NotAssignable = {
                rt::temp!(t_8, [NotAssignable; 3]);
                let a_9 = t_8.p() as *mut NotAssignable;
                NotAssignable::ctor(a_9, 4);
                NotAssignable::ctor(a_9.add(1), 5);
                NotAssignable::ctor(a_9.add(2), 6);
                ZoneVector_NotAssignable::new_initializer_list_NotAssignable(
                    initializer_list_NotAssignable { __begin_: t_8.live() as *const NotAssignable, __size_: 3 },
                    TestWithZone::zone(this as *mut TestWithZone),
                )
            };
            let _v3 = rt::guard(&raw mut v3);
            ZoneVector_NotAssignable::internal_op_assign_ZoneVector_NotAssignable_ref_4edc8(
                &raw mut v3,
                optional_ZoneVector_NotAssignable::value(&raw mut v1),
            );
            __optional_destruct_base_ZoneVector_NotAssignable_0::reset(&raw mut v1.base.base.base.base.base.base);
            Self::CheckConsistency_NotAssignable(
                this,
                &raw mut v3,
                initializer_list_i32 { __begin_: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size_: 3 },
            );
            // Move assignment.
            {
                let mut v4 = rt::room!(ZoneVector_NotAssignable);
                ZoneVector_NotAssignable::internal_ctor_ZoneVector_NotAssignable_ref_0335b(&raw mut v4, &raw mut v3);
                let _v4 = rt::guard(&raw mut v4);
                Self::CheckConsistency_NotAssignable(
                    this,
                    &raw mut v4,
                    initializer_list_i32 { __begin_: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size_: 3 },
                );
            }
            Self::CheckConsistency_NotAssignable(this, &raw mut v3, initializer_list_i32::new());
        }
        LiveSet_NotAssignable::CheckEmpty(live_set_NotAssignable());
    }

    #[inline]
    pub unsafe fn Basic_Trivial(this: *mut Self) {
        // Constructor with definition.
        let mut v = ZoneVector_Trivial::new_usize(1, Trivial::new(1), TestWithZone::zone(this as *mut TestWithZone));
        Self::CheckConsistency_Trivial(
            this,
            &raw mut v,
            initializer_list_i32 { __begin_: &[1i32] as *const [i32; 1] as *const i32, __size_: 1 },
        );
        LiveSet_Trivial::CheckEmpty(live_set_Trivial());
        // Constructor with initializer list.
        let mut v = ZoneVector_Trivial::new_initializer_list_Trivial(
            initializer_list_Trivial {
                __begin_: &[Trivial::new(1), Trivial::new(2), Trivial::new(3)] as *const [Trivial; 3] as *const Trivial,
                __size_: 3,
            },
            TestWithZone::zone(this as *mut TestWithZone),
        );
        Self::CheckConsistency_Trivial(
            this,
            &raw mut v,
            initializer_list_i32 { __begin_: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size_: 3 },
        );
        LiveSet_Trivial::CheckEmpty(live_set_Trivial());
        {
            let mut v1 = optional_ZoneVector_Trivial::new();
            let _v1 = rt::guard(&raw mut v1);
            optional_ZoneVector_Trivial::emplace_Trivial_Zone_ptr_0(
                &raw mut v1,
                initializer_list_Trivial {
                    __begin_: &[Trivial::new(1), Trivial::new(2), Trivial::new(3)] as *const [Trivial; 3]
                        as *const Trivial,
                    __size_: 3,
                },
                &mut TestWithZone::zone(this as *mut TestWithZone),
            );
            Self::CheckConsistency_Trivial(
                this,
                optional_ZoneVector_Trivial::value(&raw mut v1),
                initializer_list_i32 { __begin_: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size_: 3 },
            );
            {
                // Copy assignment with growth.
                let mut v2 = rt::room!(ZoneVector_Trivial);
                ZoneVector_Trivial::internal_ctor_ZoneVector_Trivial_ref_8ab9c(
                    &raw mut v2,
                    optional_ZoneVector_Trivial::value(&raw mut v1),
                );
                __optional_destruct_base_ZoneVector_Trivial_0::reset(&raw mut v1.base.base.base.base.base.base);
                Self::CheckConsistency_Trivial(
                    this,
                    &raw mut v2,
                    initializer_list_i32 { __begin_: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size_: 3 },
                );
            }
            optional_ZoneVector_Trivial::emplace_Trivial_Zone_ptr_0(
                &raw mut v1,
                initializer_list_Trivial {
                    __begin_: &[Trivial::new(1), Trivial::new(2), Trivial::new(3)] as *const [Trivial; 3]
                        as *const Trivial,
                    __size_: 3,
                },
                &mut TestWithZone::zone(this as *mut TestWithZone),
            );
            Self::CheckConsistency_Trivial(
                this,
                optional_ZoneVector_Trivial::value(&raw mut v1),
                initializer_list_i32 { __begin_: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size_: 3 },
            );
            // Copy assignment without growth.
            let mut v3 = ZoneVector_Trivial::new_initializer_list_Trivial(
                initializer_list_Trivial {
                    __begin_: &[Trivial::new(4), Trivial::new(5), Trivial::new(6)] as *const [Trivial; 3]
                        as *const Trivial,
                    __size_: 3,
                },
                TestWithZone::zone(this as *mut TestWithZone),
            );
            ZoneVector_Trivial::internal_op_assign_ZoneVector_Trivial_ref_752a5(
                &raw mut v3,
                optional_ZoneVector_Trivial::value(&raw mut v1),
            );
            __optional_destruct_base_ZoneVector_Trivial_0::reset(&raw mut v1.base.base.base.base.base.base);
            Self::CheckConsistency_Trivial(
                this,
                &raw mut v3,
                initializer_list_i32 { __begin_: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size_: 3 },
            );
            // Move assignment.
            {
                let mut v4 = rt::room!(ZoneVector_Trivial);
                ZoneVector_Trivial::internal_ctor_ZoneVector_Trivial_ref_0f33c(&raw mut v4, &raw mut v3);
                Self::CheckConsistency_Trivial(
                    this,
                    &raw mut v4,
                    initializer_list_i32 { __begin_: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size_: 3 },
                );
            }
            Self::CheckConsistency_Trivial(this, &raw mut v3, initializer_list_i32::new());
        }
        LiveSet_Trivial::CheckEmpty(live_set_Trivial());
    }

    #[inline]
    pub unsafe fn Assign_CopyAssignable(this: *mut Self) {
        {
            // Assign with sufficient capacity.
            let mut v: ZoneVector_CopyAssignable = {
                rt::temp!(t_1, [CopyAssignable; 3]);
                let a_2 = t_1.p() as *mut CopyAssignable;
                CopyAssignable::ctor(a_2, 1);
                CopyAssignable::ctor(a_2.add(1), 2);
                CopyAssignable::ctor(a_2.add(2), 3);
                ZoneVector_CopyAssignable::new_initializer_list_CopyAssignable(
                    initializer_list_CopyAssignable { __begin_: t_1.live() as *const CopyAssignable, __size_: 3 },
                    TestWithZone::zone(this as *mut TestWithZone),
                )
            };
            let _v = rt::guard(&raw mut v);
            {
                rt::temp!(t_3, CopyAssignable);
                CopyAssignable::ctor(t_3.p(), 4);
                ZoneVector_CopyAssignable::assign(&raw mut v, 2, t_3.live());
            }
            Self::CheckConsistency_CopyAssignable(
                this,
                &raw mut v,
                initializer_list_i32 { __begin_: &[4i32, 4] as *const [i32; 2] as *const i32, __size_: 2 },
            );
            // This time, capacity > size.
            {
                rt::temp!(t_4, CopyAssignable);
                CopyAssignable::ctor(t_4.p(), 5);
                ZoneVector_CopyAssignable::assign(&raw mut v, 3, t_4.live());
            }
            Self::CheckConsistency_CopyAssignable(
                this,
                &raw mut v,
                initializer_list_i32 { __begin_: &[5i32, 5, 5] as *const [i32; 3] as *const i32, __size_: 3 },
            );
        }
        {
            // Assign with capacity growth.
            let mut v: ZoneVector_CopyAssignable = {
                rt::temp!(t_5, [CopyAssignable; 1]);
                let a_6 = t_5.p() as *mut CopyAssignable;
                CopyAssignable::ctor(a_6, 1);
                ZoneVector_CopyAssignable::new_initializer_list_CopyAssignable(
                    initializer_list_CopyAssignable { __begin_: t_5.live() as *const CopyAssignable, __size_: 1 },
                    TestWithZone::zone(this as *mut TestWithZone),
                )
            };
            let _v_2 = rt::guard(&raw mut v);
            {
                rt::temp!(t_7, CopyAssignable);
                CopyAssignable::ctor(t_7.p(), 4);
                ZoneVector_CopyAssignable::assign(&raw mut v, 2, t_7.live());
            }
            Self::CheckConsistency_CopyAssignable(
                this,
                &raw mut v,
                initializer_list_i32 { __begin_: &[4i32, 4] as *const [i32; 2] as *const i32, __size_: 2 },
            );
        }
        LiveSet_CopyAssignable::CheckEmpty(live_set_CopyAssignable());
    }

    #[inline]
    pub unsafe fn Assign_MoveAssignable(this: *mut Self) {
        {
            // Assign with sufficient capacity.
            let mut v: ZoneVector_MoveAssignable = {
                rt::temp!(t_1, [MoveAssignable; 3]);
                let a_2 = t_1.p() as *mut MoveAssignable;
                MoveAssignable::ctor(a_2, 1);
                MoveAssignable::ctor(a_2.add(1), 2);
                MoveAssignable::ctor(a_2.add(2), 3);
                ZoneVector_MoveAssignable::new_initializer_list_MoveAssignable(
                    initializer_list_MoveAssignable { __begin_: t_1.live() as *const MoveAssignable, __size_: 3 },
                    TestWithZone::zone(this as *mut TestWithZone),
                )
            };
            let _v = rt::guard(&raw mut v);
            {
                rt::temp!(t_3, MoveAssignable);
                MoveAssignable::ctor(t_3.p(), 4);
                ZoneVector_MoveAssignable::assign(&raw mut v, 2, t_3.live());
            }
            Self::CheckConsistency_MoveAssignable(
                this,
                &raw mut v,
                initializer_list_i32 { __begin_: &[4i32, 4] as *const [i32; 2] as *const i32, __size_: 2 },
            );
            // This time, capacity > size.
            {
                rt::temp!(t_4, MoveAssignable);
                MoveAssignable::ctor(t_4.p(), 5);
                ZoneVector_MoveAssignable::assign(&raw mut v, 3, t_4.live());
            }
            Self::CheckConsistency_MoveAssignable(
                this,
                &raw mut v,
                initializer_list_i32 { __begin_: &[5i32, 5, 5] as *const [i32; 3] as *const i32, __size_: 3 },
            );
        }
        {
            // Assign with capacity growth.
            let mut v: ZoneVector_MoveAssignable = {
                rt::temp!(t_5, [MoveAssignable; 1]);
                let a_6 = t_5.p() as *mut MoveAssignable;
                MoveAssignable::ctor(a_6, 1);
                ZoneVector_MoveAssignable::new_initializer_list_MoveAssignable(
                    initializer_list_MoveAssignable { __begin_: t_5.live() as *const MoveAssignable, __size_: 1 },
                    TestWithZone::zone(this as *mut TestWithZone),
                )
            };
            let _v_2 = rt::guard(&raw mut v);
            {
                rt::temp!(t_7, MoveAssignable);
                MoveAssignable::ctor(t_7.p(), 4);
                ZoneVector_MoveAssignable::assign(&raw mut v, 2, t_7.live());
            }
            Self::CheckConsistency_MoveAssignable(
                this,
                &raw mut v,
                initializer_list_i32 { __begin_: &[4i32, 4] as *const [i32; 2] as *const i32, __size_: 2 },
            );
        }
        LiveSet_MoveAssignable::CheckEmpty(live_set_MoveAssignable());
    }

    #[inline]
    pub unsafe fn Assign_NotAssignable(this: *mut Self) {
        {
            // Assign with sufficient capacity.
            let mut v: ZoneVector_NotAssignable = {
                rt::temp!(t_1, [NotAssignable; 3]);
                let a_2 = t_1.p() as *mut NotAssignable;
                NotAssignable::ctor(a_2, 1);
                NotAssignable::ctor(a_2.add(1), 2);
                NotAssignable::ctor(a_2.add(2), 3);
                ZoneVector_NotAssignable::new_initializer_list_NotAssignable(
                    initializer_list_NotAssignable { __begin_: t_1.live() as *const NotAssignable, __size_: 3 },
                    TestWithZone::zone(this as *mut TestWithZone),
                )
            };
            let _v = rt::guard(&raw mut v);
            {
                rt::temp!(t_3, NotAssignable);
                NotAssignable::ctor(t_3.p(), 4);
                ZoneVector_NotAssignable::assign(&raw mut v, 2, t_3.live());
            }
            Self::CheckConsistency_NotAssignable(
                this,
                &raw mut v,
                initializer_list_i32 { __begin_: &[4i32, 4] as *const [i32; 2] as *const i32, __size_: 2 },
            );
            // This time, capacity > size.
            {
                rt::temp!(t_4, NotAssignable);
                NotAssignable::ctor(t_4.p(), 5);
                ZoneVector_NotAssignable::assign(&raw mut v, 3, t_4.live());
            }
            Self::CheckConsistency_NotAssignable(
                this,
                &raw mut v,
                initializer_list_i32 { __begin_: &[5i32, 5, 5] as *const [i32; 3] as *const i32, __size_: 3 },
            );
        }
        {
            // Assign with capacity growth.
            let mut v: ZoneVector_NotAssignable = {
                rt::temp!(t_5, [NotAssignable; 1]);
                let a_6 = t_5.p() as *mut NotAssignable;
                NotAssignable::ctor(a_6, 1);
                ZoneVector_NotAssignable::new_initializer_list_NotAssignable(
                    initializer_list_NotAssignable { __begin_: t_5.live() as *const NotAssignable, __size_: 1 },
                    TestWithZone::zone(this as *mut TestWithZone),
                )
            };
            let _v_2 = rt::guard(&raw mut v);
            {
                rt::temp!(t_7, NotAssignable);
                NotAssignable::ctor(t_7.p(), 4);
                ZoneVector_NotAssignable::assign(&raw mut v, 2, t_7.live());
            }
            Self::CheckConsistency_NotAssignable(
                this,
                &raw mut v,
                initializer_list_i32 { __begin_: &[4i32, 4] as *const [i32; 2] as *const i32, __size_: 2 },
            );
        }
        LiveSet_NotAssignable::CheckEmpty(live_set_NotAssignable());
    }

    #[inline]
    pub unsafe fn Assign_Trivial(this: *mut Self) {
        // Assign with sufficient capacity.
        let mut v = ZoneVector_Trivial::new_initializer_list_Trivial(
            initializer_list_Trivial {
                __begin_: &[Trivial::new(1), Trivial::new(2), Trivial::new(3)] as *const [Trivial; 3] as *const Trivial,
                __size_: 3,
            },
            TestWithZone::zone(this as *mut TestWithZone),
        );
        ZoneVector_Trivial::assign(&raw mut v, 2, &Trivial::new(4));
        Self::CheckConsistency_Trivial(
            this,
            &raw mut v,
            initializer_list_i32 { __begin_: &[4i32, 4] as *const [i32; 2] as *const i32, __size_: 2 },
        );
        // This time, capacity > size.
        ZoneVector_Trivial::assign(&raw mut v, 3, &Trivial::new(5));
        Self::CheckConsistency_Trivial(
            this,
            &raw mut v,
            initializer_list_i32 { __begin_: &[5i32, 5, 5] as *const [i32; 3] as *const i32, __size_: 3 },
        );
        // Assign with capacity growth.
        let mut v = ZoneVector_Trivial::new_initializer_list_Trivial(
            initializer_list_Trivial {
                __begin_: &[Trivial::new(1)] as *const [Trivial; 1] as *const Trivial,
                __size_: 1,
            },
            TestWithZone::zone(this as *mut TestWithZone),
        );
        ZoneVector_Trivial::assign(&raw mut v, 2, &Trivial::new(4));
        Self::CheckConsistency_Trivial(
            this,
            &raw mut v,
            initializer_list_i32 { __begin_: &[4i32, 4] as *const [i32; 2] as *const i32, __size_: 2 },
        );
        LiveSet_Trivial::CheckEmpty(live_set_Trivial());
    }

    #[inline]
    pub unsafe fn Insert_CopyAssignable(this: *mut Self) {
        // Check that we can insert (by iterator) in the right positions.
        {
            let mut v: ZoneVector_CopyAssignable = {
                rt::temp!(t_1, [CopyAssignable; 2]);
                let a_2 = t_1.p() as *mut CopyAssignable;
                CopyAssignable::ctor(a_2, 2);
                CopyAssignable::ctor(a_2.add(1), 4);
                ZoneVector_CopyAssignable::new_initializer_list_CopyAssignable(
                    initializer_list_CopyAssignable { __begin_: t_1.live() as *const CopyAssignable, __size_: 2 },
                    TestWithZone::zone(this as *mut TestWithZone),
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
                ZoneVector_CopyAssignable::insert_3cd3(
                    &raw mut v,
                    ZoneVector_CopyAssignable::at(&raw mut v, 0),
                    &raw mut src1 as *mut CopyAssignable,
                    end_CopyAssignable_1(&raw mut src1),
                );
                ZoneVector_CopyAssignable::insert_3cd3(
                    &raw mut v,
                    ZoneVector_CopyAssignable::at(&raw mut v, 2),
                    &raw mut src3 as *mut CopyAssignable,
                    end_CopyAssignable_1(&raw mut src3),
                );
                ZoneVector_CopyAssignable::insert_3cd3(
                    &raw mut v,
                    ZoneVector_CopyAssignable::end(&raw mut v),
                    &raw mut src5 as *mut CopyAssignable,
                    end_CopyAssignable_1(&raw mut src5),
                );
            }
            Self::CheckConsistency_CopyAssignable(
                this,
                &raw mut v,
                initializer_list_i32 { __begin_: &[1i32, 2, 3, 4, 5] as *const [i32; 5] as *const i32, __size_: 5 },
            );
        }
        // Check that we can insert (by count) in the right positions.
        {
            let mut v: ZoneVector_CopyAssignable = {
                rt::temp!(t_3, [CopyAssignable; 2]);
                let a_4 = t_3.p() as *mut CopyAssignable;
                CopyAssignable::ctor(a_4, 2);
                CopyAssignable::ctor(a_4.add(1), 4);
                ZoneVector_CopyAssignable::new_initializer_list_CopyAssignable(
                    initializer_list_CopyAssignable { __begin_: t_3.live() as *const CopyAssignable, __size_: 2 },
                    TestWithZone::zone(this as *mut TestWithZone),
                )
            };
            let _v_2 = rt::guard(&raw mut v);
            {
                rt::temp!(t_5, CopyAssignable);
                ZoneVector_CopyAssignable::insert(&raw mut v, ZoneVector_CopyAssignable::at(&raw mut v, 0), 1, {
                    CopyAssignable::ctor(t_5.p(), 1);
                    t_5.live()
                })
            };
            {
                rt::temp!(t_6, CopyAssignable);
                ZoneVector_CopyAssignable::insert(&raw mut v, ZoneVector_CopyAssignable::at(&raw mut v, 2), 1, {
                    CopyAssignable::ctor(t_6.p(), 3);
                    t_6.live()
                })
            };
            {
                rt::temp!(t_7, CopyAssignable);
                ZoneVector_CopyAssignable::insert(&raw mut v, ZoneVector_CopyAssignable::end(&raw mut v), 1, {
                    CopyAssignable::ctor(t_7.p(), 5);
                    t_7.live()
                })
            };
            Self::CheckConsistency_CopyAssignable(
                this,
                &raw mut v,
                initializer_list_i32 { __begin_: &[1i32, 2, 3, 4, 5] as *const [i32; 5] as *const i32, __size_: 5 },
            );
        }
        // Test the "insufficient capacity" case in PrepareForInsertion.
        {
            let mut v = ZoneVector_CopyAssignable::new(TestWithZone::zone(this as *mut TestWithZone));
            let _v_3 = rt::guard(&raw mut v);
            let _cmp = CmpEQImpl_i32_usize(0, ZoneVector_CopyAssignable::capacity(&raw const v));
            rt::check!(_cmp, V8_Fatal, c"0 == v.capacity()");
            {
                rt::temp!(t_8, CopyAssignable);
                ZoneVector_CopyAssignable::insert(&raw mut v, ZoneVector_CopyAssignable::begin(&raw mut v), 1, {
                    CopyAssignable::ctor(t_8.p(), 5);
                    t_8.live()
                })
            };
            Self::CheckConsistency_CopyAssignable(
                this,
                &raw mut v,
                initializer_list_i32 { __begin_: &[5i32] as *const [i32; 1] as *const i32, __size_: 1 },
            );
            {
                let mut src = rt::room!([CopyAssignable; 4]);
                CopyAssignable::ctor(&raw mut src as *mut CopyAssignable, 1);
                CopyAssignable::ctor((&raw mut src as *mut CopyAssignable).add(1), 2);
                CopyAssignable::ctor((&raw mut src as *mut CopyAssignable).add(2), 3);
                CopyAssignable::ctor((&raw mut src as *mut CopyAssignable).add(3), 4);
                let _src = rt::guard(&raw mut src);
                ZoneVector_CopyAssignable::insert_3cd3(
                    &raw mut v,
                    ZoneVector_CopyAssignable::begin(&raw mut v),
                    &raw mut src as *mut CopyAssignable,
                    end_CopyAssignable_4(&raw mut src),
                );
            }
            Self::CheckConsistency_CopyAssignable(
                this,
                &raw mut v,
                initializer_list_i32 { __begin_: &[1i32, 2, 3, 4, 5] as *const [i32; 5] as *const i32, __size_: 5 },
            );
        }
        // Test "case 1" of sufficient capacity in PrepareForInsertion.
        {
            let mut v: ZoneVector_CopyAssignable = {
                rt::large_temp!(t_9, [CopyAssignable; 5]);
                let a_10 = t_9.p() as *mut CopyAssignable;
                CopyAssignable::ctor(a_10, 1);
                CopyAssignable::ctor(a_10.add(1), 2);
                CopyAssignable::ctor(a_10.add(2), 3);
                CopyAssignable::ctor(a_10.add(3), 4);
                CopyAssignable::ctor(a_10.add(4), 5);
                ZoneVector_CopyAssignable::new_initializer_list_CopyAssignable(
                    initializer_list_CopyAssignable { __begin_: t_9.live() as *const CopyAssignable, __size_: 5 },
                    TestWithZone::zone(this as *mut TestWithZone),
                )
            };
            let _v_4 = rt::guard(&raw mut v);
            ZoneVector_CopyAssignable::reserve(&raw mut v, 10);
            let _cmp = CmpEQImpl_i32_usize(10, ZoneVector_CopyAssignable::capacity(&raw const v));
            rt::check!(_cmp, V8_Fatal, c"10 == v.capacity()");
            Self::CheckConsistency_CopyAssignable(
                this,
                &raw mut v,
                initializer_list_i32 { __begin_: &[1i32, 2, 3, 4, 5] as *const [i32; 5] as *const i32, __size_: 5 },
            );
            {
                let mut src = rt::room!([CopyAssignable; 4]);
                CopyAssignable::ctor(&raw mut src as *mut CopyAssignable, 11);
                CopyAssignable::ctor((&raw mut src as *mut CopyAssignable).add(1), 12);
                CopyAssignable::ctor((&raw mut src as *mut CopyAssignable).add(2), 13);
                CopyAssignable::ctor((&raw mut src as *mut CopyAssignable).add(3), 14);
                let _src_2 = rt::guard(&raw mut src);
                ZoneVector_CopyAssignable::insert_3cd3(
                    &raw mut v,
                    ZoneVector_CopyAssignable::at(&raw mut v, 3),
                    &raw mut src as *mut CopyAssignable,
                    end_CopyAssignable_4(&raw mut src),
                );
            }
            Self::CheckConsistency_CopyAssignable(
                this,
                &raw mut v,
                initializer_list_i32 {
                    __begin_: &[1i32, 2, 3, 11, 12, 13, 14, 4, 5] as *const [i32; 9] as *const i32,
                    __size_: 9,
                },
            );
        }
        // Test "case 2" of sufficient capacity in PrepareForInsertion.
        {
            let mut v: ZoneVector_CopyAssignable = {
                rt::large_temp!(t_11, [CopyAssignable; 5]);
                let a_12 = t_11.p() as *mut CopyAssignable;
                CopyAssignable::ctor(a_12, 1);
                CopyAssignable::ctor(a_12.add(1), 2);
                CopyAssignable::ctor(a_12.add(2), 3);
                CopyAssignable::ctor(a_12.add(3), 4);
                CopyAssignable::ctor(a_12.add(4), 5);
                ZoneVector_CopyAssignable::new_initializer_list_CopyAssignable(
                    initializer_list_CopyAssignable { __begin_: t_11.live() as *const CopyAssignable, __size_: 5 },
                    TestWithZone::zone(this as *mut TestWithZone),
                )
            };
            let _v_5 = rt::guard(&raw mut v);
            ZoneVector_CopyAssignable::reserve(&raw mut v, 10);
            {
                let mut src = rt::room!([CopyAssignable; 2]);
                CopyAssignable::ctor(&raw mut src as *mut CopyAssignable, 11);
                CopyAssignable::ctor((&raw mut src as *mut CopyAssignable).add(1), 12);
                let _src_3 = rt::guard(&raw mut src);
                ZoneVector_CopyAssignable::insert_3cd3(
                    &raw mut v,
                    ZoneVector_CopyAssignable::at(&raw mut v, 2),
                    &raw mut src as *mut CopyAssignable,
                    end_CopyAssignable_2(&raw mut src),
                );
            }
            Self::CheckConsistency_CopyAssignable(
                this,
                &raw mut v,
                initializer_list_i32 {
                    __begin_: &[1i32, 2, 11, 12, 3, 4, 5] as *const [i32; 7] as *const i32,
                    __size_: 7,
                },
            );
        }
        LiveSet_CopyAssignable::CheckEmpty(live_set_CopyAssignable());
        // For good measure, test the edge case where we're inserting exactly
        // as many elements as we're moving.
        {
            let mut v: ZoneVector_CopyAssignable = {
                rt::temp!(t_13, [CopyAssignable; 4]);
                let a_14 = t_13.p() as *mut CopyAssignable;
                CopyAssignable::ctor(a_14, 1);
                CopyAssignable::ctor(a_14.add(1), 2);
                CopyAssignable::ctor(a_14.add(2), 3);
                CopyAssignable::ctor(a_14.add(3), 4);
                ZoneVector_CopyAssignable::new_initializer_list_CopyAssignable(
                    initializer_list_CopyAssignable { __begin_: t_13.live() as *const CopyAssignable, __size_: 4 },
                    TestWithZone::zone(this as *mut TestWithZone),
                )
            };
            let _v_6 = rt::guard(&raw mut v);
            ZoneVector_CopyAssignable::reserve(&raw mut v, 10);
            {
                let mut src = rt::room!([CopyAssignable; 2]);
                CopyAssignable::ctor(&raw mut src as *mut CopyAssignable, 11);
                CopyAssignable::ctor((&raw mut src as *mut CopyAssignable).add(1), 12);
                let _src_4 = rt::guard(&raw mut src);
                ZoneVector_CopyAssignable::insert_3cd3(
                    &raw mut v,
                    ZoneVector_CopyAssignable::at(&raw mut v, 2),
                    &raw mut src as *mut CopyAssignable,
                    end_CopyAssignable_2(&raw mut src),
                );
            }
        }
    }

    #[inline]
    pub unsafe fn Insert_MoveAssignable(this: *mut Self) {
        // Check that we can insert (by iterator) in the right positions.
        {
            let mut v: ZoneVector_MoveAssignable = {
                rt::temp!(t_1, [MoveAssignable; 2]);
                let a_2 = t_1.p() as *mut MoveAssignable;
                MoveAssignable::ctor(a_2, 2);
                MoveAssignable::ctor(a_2.add(1), 4);
                ZoneVector_MoveAssignable::new_initializer_list_MoveAssignable(
                    initializer_list_MoveAssignable { __begin_: t_1.live() as *const MoveAssignable, __size_: 2 },
                    TestWithZone::zone(this as *mut TestWithZone),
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
                ZoneVector_MoveAssignable::insert_5de8(
                    &raw mut v,
                    ZoneVector_MoveAssignable::at(&raw mut v, 0),
                    &raw mut src1 as *mut MoveAssignable,
                    end_MoveAssignable_1(&raw mut src1),
                );
                ZoneVector_MoveAssignable::insert_5de8(
                    &raw mut v,
                    ZoneVector_MoveAssignable::at(&raw mut v, 2),
                    &raw mut src3 as *mut MoveAssignable,
                    end_MoveAssignable_1(&raw mut src3),
                );
                ZoneVector_MoveAssignable::insert_5de8(
                    &raw mut v,
                    ZoneVector_MoveAssignable::end(&raw mut v),
                    &raw mut src5 as *mut MoveAssignable,
                    end_MoveAssignable_1(&raw mut src5),
                );
            }
            Self::CheckConsistency_MoveAssignable(
                this,
                &raw mut v,
                initializer_list_i32 { __begin_: &[1i32, 2, 3, 4, 5] as *const [i32; 5] as *const i32, __size_: 5 },
            );
        }
        // Check that we can insert (by count) in the right positions.
        {
            let mut v: ZoneVector_MoveAssignable = {
                rt::temp!(t_3, [MoveAssignable; 2]);
                let a_4 = t_3.p() as *mut MoveAssignable;
                MoveAssignable::ctor(a_4, 2);
                MoveAssignable::ctor(a_4.add(1), 4);
                ZoneVector_MoveAssignable::new_initializer_list_MoveAssignable(
                    initializer_list_MoveAssignable { __begin_: t_3.live() as *const MoveAssignable, __size_: 2 },
                    TestWithZone::zone(this as *mut TestWithZone),
                )
            };
            let _v_2 = rt::guard(&raw mut v);
            {
                rt::temp!(t_5, MoveAssignable);
                ZoneVector_MoveAssignable::insert(&raw mut v, ZoneVector_MoveAssignable::at(&raw mut v, 0), 1, {
                    MoveAssignable::ctor(t_5.p(), 1);
                    t_5.live()
                })
            };
            {
                rt::temp!(t_6, MoveAssignable);
                ZoneVector_MoveAssignable::insert(&raw mut v, ZoneVector_MoveAssignable::at(&raw mut v, 2), 1, {
                    MoveAssignable::ctor(t_6.p(), 3);
                    t_6.live()
                })
            };
            {
                rt::temp!(t_7, MoveAssignable);
                ZoneVector_MoveAssignable::insert(&raw mut v, ZoneVector_MoveAssignable::end(&raw mut v), 1, {
                    MoveAssignable::ctor(t_7.p(), 5);
                    t_7.live()
                })
            };
            Self::CheckConsistency_MoveAssignable(
                this,
                &raw mut v,
                initializer_list_i32 { __begin_: &[1i32, 2, 3, 4, 5] as *const [i32; 5] as *const i32, __size_: 5 },
            );
        }
        // Test the "insufficient capacity" case in PrepareForInsertion.
        {
            let mut v = ZoneVector_MoveAssignable::new(TestWithZone::zone(this as *mut TestWithZone));
            let _v_3 = rt::guard(&raw mut v);
            let _cmp = CmpEQImpl_i32_usize(0, ZoneVector_MoveAssignable::capacity(&raw const v));
            rt::check!(_cmp, V8_Fatal, c"0 == v.capacity()");
            {
                rt::temp!(t_8, MoveAssignable);
                ZoneVector_MoveAssignable::insert(&raw mut v, ZoneVector_MoveAssignable::begin(&raw mut v), 1, {
                    MoveAssignable::ctor(t_8.p(), 5);
                    t_8.live()
                })
            };
            Self::CheckConsistency_MoveAssignable(
                this,
                &raw mut v,
                initializer_list_i32 { __begin_: &[5i32] as *const [i32; 1] as *const i32, __size_: 1 },
            );
            {
                let mut src = rt::room!([MoveAssignable; 4]);
                MoveAssignable::ctor(&raw mut src as *mut MoveAssignable, 1);
                MoveAssignable::ctor((&raw mut src as *mut MoveAssignable).add(1), 2);
                MoveAssignable::ctor((&raw mut src as *mut MoveAssignable).add(2), 3);
                MoveAssignable::ctor((&raw mut src as *mut MoveAssignable).add(3), 4);
                let _src = rt::guard(&raw mut src);
                ZoneVector_MoveAssignable::insert_5de8(
                    &raw mut v,
                    ZoneVector_MoveAssignable::begin(&raw mut v),
                    &raw mut src as *mut MoveAssignable,
                    end_MoveAssignable_4(&raw mut src),
                );
            }
            Self::CheckConsistency_MoveAssignable(
                this,
                &raw mut v,
                initializer_list_i32 { __begin_: &[1i32, 2, 3, 4, 5] as *const [i32; 5] as *const i32, __size_: 5 },
            );
        }
        // Test "case 1" of sufficient capacity in PrepareForInsertion.
        {
            let mut v: ZoneVector_MoveAssignable = {
                rt::large_temp!(t_9, [MoveAssignable; 5]);
                let a_10 = t_9.p() as *mut MoveAssignable;
                MoveAssignable::ctor(a_10, 1);
                MoveAssignable::ctor(a_10.add(1), 2);
                MoveAssignable::ctor(a_10.add(2), 3);
                MoveAssignable::ctor(a_10.add(3), 4);
                MoveAssignable::ctor(a_10.add(4), 5);
                ZoneVector_MoveAssignable::new_initializer_list_MoveAssignable(
                    initializer_list_MoveAssignable { __begin_: t_9.live() as *const MoveAssignable, __size_: 5 },
                    TestWithZone::zone(this as *mut TestWithZone),
                )
            };
            let _v_4 = rt::guard(&raw mut v);
            ZoneVector_MoveAssignable::reserve(&raw mut v, 10);
            let _cmp = CmpEQImpl_i32_usize(10, ZoneVector_MoveAssignable::capacity(&raw const v));
            rt::check!(_cmp, V8_Fatal, c"10 == v.capacity()");
            Self::CheckConsistency_MoveAssignable(
                this,
                &raw mut v,
                initializer_list_i32 { __begin_: &[1i32, 2, 3, 4, 5] as *const [i32; 5] as *const i32, __size_: 5 },
            );
            {
                let mut src = rt::room!([MoveAssignable; 4]);
                MoveAssignable::ctor(&raw mut src as *mut MoveAssignable, 11);
                MoveAssignable::ctor((&raw mut src as *mut MoveAssignable).add(1), 12);
                MoveAssignable::ctor((&raw mut src as *mut MoveAssignable).add(2), 13);
                MoveAssignable::ctor((&raw mut src as *mut MoveAssignable).add(3), 14);
                let _src_2 = rt::guard(&raw mut src);
                ZoneVector_MoveAssignable::insert_5de8(
                    &raw mut v,
                    ZoneVector_MoveAssignable::at(&raw mut v, 3),
                    &raw mut src as *mut MoveAssignable,
                    end_MoveAssignable_4(&raw mut src),
                );
            }
            Self::CheckConsistency_MoveAssignable(
                this,
                &raw mut v,
                initializer_list_i32 {
                    __begin_: &[1i32, 2, 3, 11, 12, 13, 14, 4, 5] as *const [i32; 9] as *const i32,
                    __size_: 9,
                },
            );
        }
        // Test "case 2" of sufficient capacity in PrepareForInsertion.
        {
            let mut v: ZoneVector_MoveAssignable = {
                rt::large_temp!(t_11, [MoveAssignable; 5]);
                let a_12 = t_11.p() as *mut MoveAssignable;
                MoveAssignable::ctor(a_12, 1);
                MoveAssignable::ctor(a_12.add(1), 2);
                MoveAssignable::ctor(a_12.add(2), 3);
                MoveAssignable::ctor(a_12.add(3), 4);
                MoveAssignable::ctor(a_12.add(4), 5);
                ZoneVector_MoveAssignable::new_initializer_list_MoveAssignable(
                    initializer_list_MoveAssignable { __begin_: t_11.live() as *const MoveAssignable, __size_: 5 },
                    TestWithZone::zone(this as *mut TestWithZone),
                )
            };
            let _v_5 = rt::guard(&raw mut v);
            ZoneVector_MoveAssignable::reserve(&raw mut v, 10);
            {
                let mut src = rt::room!([MoveAssignable; 2]);
                MoveAssignable::ctor(&raw mut src as *mut MoveAssignable, 11);
                MoveAssignable::ctor((&raw mut src as *mut MoveAssignable).add(1), 12);
                let _src_3 = rt::guard(&raw mut src);
                ZoneVector_MoveAssignable::insert_5de8(
                    &raw mut v,
                    ZoneVector_MoveAssignable::at(&raw mut v, 2),
                    &raw mut src as *mut MoveAssignable,
                    end_MoveAssignable_2(&raw mut src),
                );
            }
            Self::CheckConsistency_MoveAssignable(
                this,
                &raw mut v,
                initializer_list_i32 {
                    __begin_: &[1i32, 2, 11, 12, 3, 4, 5] as *const [i32; 7] as *const i32,
                    __size_: 7,
                },
            );
        }
        LiveSet_MoveAssignable::CheckEmpty(live_set_MoveAssignable());
        // For good measure, test the edge case where we're inserting exactly
        // as many elements as we're moving.
        {
            let mut v: ZoneVector_MoveAssignable = {
                rt::temp!(t_13, [MoveAssignable; 4]);
                let a_14 = t_13.p() as *mut MoveAssignable;
                MoveAssignable::ctor(a_14, 1);
                MoveAssignable::ctor(a_14.add(1), 2);
                MoveAssignable::ctor(a_14.add(2), 3);
                MoveAssignable::ctor(a_14.add(3), 4);
                ZoneVector_MoveAssignable::new_initializer_list_MoveAssignable(
                    initializer_list_MoveAssignable { __begin_: t_13.live() as *const MoveAssignable, __size_: 4 },
                    TestWithZone::zone(this as *mut TestWithZone),
                )
            };
            let _v_6 = rt::guard(&raw mut v);
            ZoneVector_MoveAssignable::reserve(&raw mut v, 10);
            {
                let mut src = rt::room!([MoveAssignable; 2]);
                MoveAssignable::ctor(&raw mut src as *mut MoveAssignable, 11);
                MoveAssignable::ctor((&raw mut src as *mut MoveAssignable).add(1), 12);
                let _src_4 = rt::guard(&raw mut src);
                ZoneVector_MoveAssignable::insert_5de8(
                    &raw mut v,
                    ZoneVector_MoveAssignable::at(&raw mut v, 2),
                    &raw mut src as *mut MoveAssignable,
                    end_MoveAssignable_2(&raw mut src),
                );
            }
        }
    }

    #[inline]
    pub unsafe fn Insert_NotAssignable(this: *mut Self) {
        // Check that we can insert (by iterator) in the right positions.
        {
            let mut v: ZoneVector_NotAssignable = {
                rt::temp!(t_1, [NotAssignable; 2]);
                let a_2 = t_1.p() as *mut NotAssignable;
                NotAssignable::ctor(a_2, 2);
                NotAssignable::ctor(a_2.add(1), 4);
                ZoneVector_NotAssignable::new_initializer_list_NotAssignable(
                    initializer_list_NotAssignable { __begin_: t_1.live() as *const NotAssignable, __size_: 2 },
                    TestWithZone::zone(this as *mut TestWithZone),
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
                ZoneVector_NotAssignable::insert_5ac9(
                    &raw mut v,
                    ZoneVector_NotAssignable::at(&raw mut v, 0),
                    &raw mut src1 as *mut NotAssignable,
                    end_NotAssignable_1(&raw mut src1),
                );
                ZoneVector_NotAssignable::insert_5ac9(
                    &raw mut v,
                    ZoneVector_NotAssignable::at(&raw mut v, 2),
                    &raw mut src3 as *mut NotAssignable,
                    end_NotAssignable_1(&raw mut src3),
                );
                ZoneVector_NotAssignable::insert_5ac9(
                    &raw mut v,
                    ZoneVector_NotAssignable::end(&raw mut v),
                    &raw mut src5 as *mut NotAssignable,
                    end_NotAssignable_1(&raw mut src5),
                );
            }
            Self::CheckConsistency_NotAssignable(
                this,
                &raw mut v,
                initializer_list_i32 { __begin_: &[1i32, 2, 3, 4, 5] as *const [i32; 5] as *const i32, __size_: 5 },
            );
        }
        // Check that we can insert (by count) in the right positions.
        {
            let mut v: ZoneVector_NotAssignable = {
                rt::temp!(t_3, [NotAssignable; 2]);
                let a_4 = t_3.p() as *mut NotAssignable;
                NotAssignable::ctor(a_4, 2);
                NotAssignable::ctor(a_4.add(1), 4);
                ZoneVector_NotAssignable::new_initializer_list_NotAssignable(
                    initializer_list_NotAssignable { __begin_: t_3.live() as *const NotAssignable, __size_: 2 },
                    TestWithZone::zone(this as *mut TestWithZone),
                )
            };
            let _v_2 = rt::guard(&raw mut v);
            {
                rt::temp!(t_5, NotAssignable);
                ZoneVector_NotAssignable::insert(&raw mut v, ZoneVector_NotAssignable::at(&raw mut v, 0), 1, {
                    NotAssignable::ctor(t_5.p(), 1);
                    t_5.live()
                })
            };
            {
                rt::temp!(t_6, NotAssignable);
                ZoneVector_NotAssignable::insert(&raw mut v, ZoneVector_NotAssignable::at(&raw mut v, 2), 1, {
                    NotAssignable::ctor(t_6.p(), 3);
                    t_6.live()
                })
            };
            {
                rt::temp!(t_7, NotAssignable);
                ZoneVector_NotAssignable::insert(&raw mut v, ZoneVector_NotAssignable::end(&raw mut v), 1, {
                    NotAssignable::ctor(t_7.p(), 5);
                    t_7.live()
                })
            };
            Self::CheckConsistency_NotAssignable(
                this,
                &raw mut v,
                initializer_list_i32 { __begin_: &[1i32, 2, 3, 4, 5] as *const [i32; 5] as *const i32, __size_: 5 },
            );
        }
        // Test the "insufficient capacity" case in PrepareForInsertion.
        {
            let mut v = ZoneVector_NotAssignable::new(TestWithZone::zone(this as *mut TestWithZone));
            let _v_3 = rt::guard(&raw mut v);
            let _cmp = CmpEQImpl_i32_usize(0, ZoneVector_NotAssignable::capacity(&raw const v));
            rt::check!(_cmp, V8_Fatal, c"0 == v.capacity()");
            {
                rt::temp!(t_8, NotAssignable);
                ZoneVector_NotAssignable::insert(&raw mut v, ZoneVector_NotAssignable::begin(&raw mut v), 1, {
                    NotAssignable::ctor(t_8.p(), 5);
                    t_8.live()
                })
            };
            Self::CheckConsistency_NotAssignable(
                this,
                &raw mut v,
                initializer_list_i32 { __begin_: &[5i32] as *const [i32; 1] as *const i32, __size_: 1 },
            );
            {
                let mut src = rt::room!([NotAssignable; 4]);
                NotAssignable::ctor(&raw mut src as *mut NotAssignable, 1);
                NotAssignable::ctor((&raw mut src as *mut NotAssignable).add(1), 2);
                NotAssignable::ctor((&raw mut src as *mut NotAssignable).add(2), 3);
                NotAssignable::ctor((&raw mut src as *mut NotAssignable).add(3), 4);
                let _src = rt::guard(&raw mut src);
                ZoneVector_NotAssignable::insert_5ac9(
                    &raw mut v,
                    ZoneVector_NotAssignable::begin(&raw mut v),
                    &raw mut src as *mut NotAssignable,
                    end_NotAssignable_4(&raw mut src),
                );
            }
            Self::CheckConsistency_NotAssignable(
                this,
                &raw mut v,
                initializer_list_i32 { __begin_: &[1i32, 2, 3, 4, 5] as *const [i32; 5] as *const i32, __size_: 5 },
            );
        }
        // Test "case 1" of sufficient capacity in PrepareForInsertion.
        {
            let mut v: ZoneVector_NotAssignable = {
                rt::large_temp!(t_9, [NotAssignable; 5]);
                let a_10 = t_9.p() as *mut NotAssignable;
                NotAssignable::ctor(a_10, 1);
                NotAssignable::ctor(a_10.add(1), 2);
                NotAssignable::ctor(a_10.add(2), 3);
                NotAssignable::ctor(a_10.add(3), 4);
                NotAssignable::ctor(a_10.add(4), 5);
                ZoneVector_NotAssignable::new_initializer_list_NotAssignable(
                    initializer_list_NotAssignable { __begin_: t_9.live() as *const NotAssignable, __size_: 5 },
                    TestWithZone::zone(this as *mut TestWithZone),
                )
            };
            let _v_4 = rt::guard(&raw mut v);
            ZoneVector_NotAssignable::reserve(&raw mut v, 10);
            let _cmp = CmpEQImpl_i32_usize(10, ZoneVector_NotAssignable::capacity(&raw const v));
            rt::check!(_cmp, V8_Fatal, c"10 == v.capacity()");
            Self::CheckConsistency_NotAssignable(
                this,
                &raw mut v,
                initializer_list_i32 { __begin_: &[1i32, 2, 3, 4, 5] as *const [i32; 5] as *const i32, __size_: 5 },
            );
            {
                let mut src = rt::room!([NotAssignable; 4]);
                NotAssignable::ctor(&raw mut src as *mut NotAssignable, 11);
                NotAssignable::ctor((&raw mut src as *mut NotAssignable).add(1), 12);
                NotAssignable::ctor((&raw mut src as *mut NotAssignable).add(2), 13);
                NotAssignable::ctor((&raw mut src as *mut NotAssignable).add(3), 14);
                let _src_2 = rt::guard(&raw mut src);
                ZoneVector_NotAssignable::insert_5ac9(
                    &raw mut v,
                    ZoneVector_NotAssignable::at(&raw mut v, 3),
                    &raw mut src as *mut NotAssignable,
                    end_NotAssignable_4(&raw mut src),
                );
            }
            Self::CheckConsistency_NotAssignable(
                this,
                &raw mut v,
                initializer_list_i32 {
                    __begin_: &[1i32, 2, 3, 11, 12, 13, 14, 4, 5] as *const [i32; 9] as *const i32,
                    __size_: 9,
                },
            );
        }
        // Test "case 2" of sufficient capacity in PrepareForInsertion.
        {
            let mut v: ZoneVector_NotAssignable = {
                rt::large_temp!(t_11, [NotAssignable; 5]);
                let a_12 = t_11.p() as *mut NotAssignable;
                NotAssignable::ctor(a_12, 1);
                NotAssignable::ctor(a_12.add(1), 2);
                NotAssignable::ctor(a_12.add(2), 3);
                NotAssignable::ctor(a_12.add(3), 4);
                NotAssignable::ctor(a_12.add(4), 5);
                ZoneVector_NotAssignable::new_initializer_list_NotAssignable(
                    initializer_list_NotAssignable { __begin_: t_11.live() as *const NotAssignable, __size_: 5 },
                    TestWithZone::zone(this as *mut TestWithZone),
                )
            };
            let _v_5 = rt::guard(&raw mut v);
            ZoneVector_NotAssignable::reserve(&raw mut v, 10);
            {
                let mut src = rt::room!([NotAssignable; 2]);
                NotAssignable::ctor(&raw mut src as *mut NotAssignable, 11);
                NotAssignable::ctor((&raw mut src as *mut NotAssignable).add(1), 12);
                let _src_3 = rt::guard(&raw mut src);
                ZoneVector_NotAssignable::insert_5ac9(
                    &raw mut v,
                    ZoneVector_NotAssignable::at(&raw mut v, 2),
                    &raw mut src as *mut NotAssignable,
                    end_NotAssignable_2(&raw mut src),
                );
            }
            Self::CheckConsistency_NotAssignable(
                this,
                &raw mut v,
                initializer_list_i32 {
                    __begin_: &[1i32, 2, 11, 12, 3, 4, 5] as *const [i32; 7] as *const i32,
                    __size_: 7,
                },
            );
        }
        LiveSet_NotAssignable::CheckEmpty(live_set_NotAssignable());
        // For good measure, test the edge case where we're inserting exactly
        // as many elements as we're moving.
        {
            let mut v: ZoneVector_NotAssignable = {
                rt::temp!(t_13, [NotAssignable; 4]);
                let a_14 = t_13.p() as *mut NotAssignable;
                NotAssignable::ctor(a_14, 1);
                NotAssignable::ctor(a_14.add(1), 2);
                NotAssignable::ctor(a_14.add(2), 3);
                NotAssignable::ctor(a_14.add(3), 4);
                ZoneVector_NotAssignable::new_initializer_list_NotAssignable(
                    initializer_list_NotAssignable { __begin_: t_13.live() as *const NotAssignable, __size_: 4 },
                    TestWithZone::zone(this as *mut TestWithZone),
                )
            };
            let _v_6 = rt::guard(&raw mut v);
            ZoneVector_NotAssignable::reserve(&raw mut v, 10);
            {
                let mut src = rt::room!([NotAssignable; 2]);
                NotAssignable::ctor(&raw mut src as *mut NotAssignable, 11);
                NotAssignable::ctor((&raw mut src as *mut NotAssignable).add(1), 12);
                let _src_4 = rt::guard(&raw mut src);
                ZoneVector_NotAssignable::insert_5ac9(
                    &raw mut v,
                    ZoneVector_NotAssignable::at(&raw mut v, 2),
                    &raw mut src as *mut NotAssignable,
                    end_NotAssignable_2(&raw mut src),
                );
            }
        }
    }

    #[inline]
    pub unsafe fn Insert_Trivial(this: *mut Self) {
        // Check that we can insert (by iterator) in the right positions.
        let mut v = ZoneVector_Trivial::new_initializer_list_Trivial(
            initializer_list_Trivial {
                __begin_: &[Trivial::new(2), Trivial::new(4)] as *const [Trivial; 2] as *const Trivial,
                __size_: 2,
            },
            TestWithZone::zone(this as *mut TestWithZone),
        );
        {
            let mut src1: [Trivial; 1] = [Trivial::new(1)];
            let mut src3: [Trivial; 1] = [Trivial::new(3)];
            let mut src5: [Trivial; 1] = [Trivial::new(5)];
            ZoneVector_Trivial::insert_Trivial_ptr_9235(
                &raw mut v,
                ZoneVector_Trivial::at(&raw mut v, 0),
                &raw mut src1 as *mut Trivial,
                end_Trivial_1(&raw mut src1),
            );
            ZoneVector_Trivial::insert_Trivial_ptr_9235(
                &raw mut v,
                ZoneVector_Trivial::at(&raw mut v, 2),
                &raw mut src3 as *mut Trivial,
                end_Trivial_1(&raw mut src3),
            );
            ZoneVector_Trivial::insert_Trivial_ptr_9235(
                &raw mut v,
                ZoneVector_Trivial::end(&raw mut v),
                &raw mut src5 as *mut Trivial,
                end_Trivial_1(&raw mut src5),
            );
        }
        Self::CheckConsistency_Trivial(
            this,
            &raw mut v,
            initializer_list_i32 { __begin_: &[1i32, 2, 3, 4, 5] as *const [i32; 5] as *const i32, __size_: 5 },
        );
        // Check that we can insert (by count) in the right positions.
        let mut v = ZoneVector_Trivial::new_initializer_list_Trivial(
            initializer_list_Trivial {
                __begin_: &[Trivial::new(2), Trivial::new(4)] as *const [Trivial; 2] as *const Trivial,
                __size_: 2,
            },
            TestWithZone::zone(this as *mut TestWithZone),
        );
        ZoneVector_Trivial::insert(&raw mut v, ZoneVector_Trivial::at(&raw mut v, 0), 1, &Trivial::new(1));
        ZoneVector_Trivial::insert(&raw mut v, ZoneVector_Trivial::at(&raw mut v, 2), 1, &Trivial::new(3));
        ZoneVector_Trivial::insert(&raw mut v, ZoneVector_Trivial::end(&raw mut v), 1, &Trivial::new(5));
        Self::CheckConsistency_Trivial(
            this,
            &raw mut v,
            initializer_list_i32 { __begin_: &[1i32, 2, 3, 4, 5] as *const [i32; 5] as *const i32, __size_: 5 },
        );
        // Test the "insufficient capacity" case in PrepareForInsertion.
        let mut v = ZoneVector_Trivial::new(TestWithZone::zone(this as *mut TestWithZone));
        let _cmp = CmpEQImpl_i32_usize(0, ZoneVector_Trivial::capacity(&raw const v));
        rt::check!(_cmp, V8_Fatal, c"0 == v.capacity()");
        ZoneVector_Trivial::insert(&raw mut v, ZoneVector_Trivial::begin(&raw mut v), 1, &Trivial::new(5));
        Self::CheckConsistency_Trivial(
            this,
            &raw mut v,
            initializer_list_i32 { __begin_: &[5i32] as *const [i32; 1] as *const i32, __size_: 1 },
        );
        {
            let mut src: [Trivial; 4] = [Trivial::new(1), Trivial::new(2), Trivial::new(3), Trivial::new(4)];
            ZoneVector_Trivial::insert_Trivial_ptr_9235(
                &raw mut v,
                ZoneVector_Trivial::begin(&raw mut v),
                &raw mut src as *mut Trivial,
                end_Trivial_4(&raw mut src),
            );
        }
        Self::CheckConsistency_Trivial(
            this,
            &raw mut v,
            initializer_list_i32 { __begin_: &[1i32, 2, 3, 4, 5] as *const [i32; 5] as *const i32, __size_: 5 },
        );
        // Test "case 1" of sufficient capacity in PrepareForInsertion.
        let mut v = ZoneVector_Trivial::new_initializer_list_Trivial(
            initializer_list_Trivial {
                __begin_: &[Trivial::new(1), Trivial::new(2), Trivial::new(3), Trivial::new(4), Trivial::new(5)]
                    as *const [Trivial; 5] as *const Trivial,
                __size_: 5,
            },
            TestWithZone::zone(this as *mut TestWithZone),
        );
        ZoneVector_Trivial::reserve(&raw mut v, 10);
        let _cmp = CmpEQImpl_i32_usize(10, ZoneVector_Trivial::capacity(&raw const v));
        rt::check!(_cmp, V8_Fatal, c"10 == v.capacity()");
        Self::CheckConsistency_Trivial(
            this,
            &raw mut v,
            initializer_list_i32 { __begin_: &[1i32, 2, 3, 4, 5] as *const [i32; 5] as *const i32, __size_: 5 },
        );
        {
            let mut src: [Trivial; 4] = [Trivial::new(11), Trivial::new(12), Trivial::new(13), Trivial::new(14)];
            ZoneVector_Trivial::insert_Trivial_ptr_9235(
                &raw mut v,
                ZoneVector_Trivial::at(&raw mut v, 3),
                &raw mut src as *mut Trivial,
                end_Trivial_4(&raw mut src),
            );
        }
        Self::CheckConsistency_Trivial(
            this,
            &raw mut v,
            initializer_list_i32 {
                __begin_: &[1i32, 2, 3, 11, 12, 13, 14, 4, 5] as *const [i32; 9] as *const i32,
                __size_: 9,
            },
        );
        // Test "case 2" of sufficient capacity in PrepareForInsertion.
        let mut v = ZoneVector_Trivial::new_initializer_list_Trivial(
            initializer_list_Trivial {
                __begin_: &[Trivial::new(1), Trivial::new(2), Trivial::new(3), Trivial::new(4), Trivial::new(5)]
                    as *const [Trivial; 5] as *const Trivial,
                __size_: 5,
            },
            TestWithZone::zone(this as *mut TestWithZone),
        );
        ZoneVector_Trivial::reserve(&raw mut v, 10);
        {
            let mut src: [Trivial; 2] = [Trivial::new(11), Trivial::new(12)];
            ZoneVector_Trivial::insert_Trivial_ptr_9235(
                &raw mut v,
                ZoneVector_Trivial::at(&raw mut v, 2),
                &raw mut src as *mut Trivial,
                end_Trivial_2(&raw mut src),
            );
        }
        Self::CheckConsistency_Trivial(
            this,
            &raw mut v,
            initializer_list_i32 { __begin_: &[1i32, 2, 11, 12, 3, 4, 5] as *const [i32; 7] as *const i32, __size_: 7 },
        );
        LiveSet_Trivial::CheckEmpty(live_set_Trivial());
        // For good measure, test the edge case where we're inserting exactly
        // as many elements as we're moving.
        let mut v = ZoneVector_Trivial::new_initializer_list_Trivial(
            initializer_list_Trivial {
                __begin_: &[Trivial::new(1), Trivial::new(2), Trivial::new(3), Trivial::new(4)] as *const [Trivial; 4]
                    as *const Trivial,
                __size_: 4,
            },
            TestWithZone::zone(this as *mut TestWithZone),
        );
        ZoneVector_Trivial::reserve(&raw mut v, 10);
        let mut src: [Trivial; 2] = [Trivial::new(11), Trivial::new(12)];
        ZoneVector_Trivial::insert_Trivial_ptr_9235(
            &raw mut v,
            ZoneVector_Trivial::at(&raw mut v, 2),
            &raw mut src as *mut Trivial,
            end_Trivial_2(&raw mut src),
        );
    }

    #[inline]
    pub unsafe fn Erase_CopyAssignable(this: *mut Self) {
        // Erase one element.
        {
            let mut v: ZoneVector_CopyAssignable = {
                rt::temp!(t_1, [CopyAssignable; 3]);
                let a_2 = t_1.p() as *mut CopyAssignable;
                CopyAssignable::ctor(a_2, 1);
                CopyAssignable::ctor(a_2.add(1), 2);
                CopyAssignable::ctor(a_2.add(2), 3);
                ZoneVector_CopyAssignable::new_initializer_list_CopyAssignable(
                    initializer_list_CopyAssignable { __begin_: t_1.live() as *const CopyAssignable, __size_: 3 },
                    TestWithZone::zone(this as *mut TestWithZone),
                )
            };
            let _v = rt::guard(&raw mut v);
            ZoneVector_CopyAssignable::erase(&raw mut v, ZoneVector_CopyAssignable::at(&raw mut v, 1));
            Self::CheckConsistency_CopyAssignable(
                this,
                &raw mut v,
                initializer_list_i32 { __begin_: &[1i32, 3] as *const [i32; 2] as *const i32, __size_: 2 },
            );
        }
        // Erase a range.
        {
            let mut v: ZoneVector_CopyAssignable = {
                rt::temp!(t_3, [CopyAssignable; 4]);
                let a_4 = t_3.p() as *mut CopyAssignable;
                CopyAssignable::ctor(a_4, 1);
                CopyAssignable::ctor(a_4.add(1), 2);
                CopyAssignable::ctor(a_4.add(2), 3);
                CopyAssignable::ctor(a_4.add(3), 4);
                ZoneVector_CopyAssignable::new_initializer_list_CopyAssignable(
                    initializer_list_CopyAssignable { __begin_: t_3.live() as *const CopyAssignable, __size_: 4 },
                    TestWithZone::zone(this as *mut TestWithZone),
                )
            };
            let _v_2 = rt::guard(&raw mut v);
            ZoneVector_CopyAssignable::erase_CopyAssignable_ptr(
                &raw mut v,
                ZoneVector_CopyAssignable::at(&raw mut v, 1),
                ZoneVector_CopyAssignable::at(&raw mut v, 3),
            );
            Self::CheckConsistency_CopyAssignable(
                this,
                &raw mut v,
                initializer_list_i32 { __begin_: &[1i32, 4] as *const [i32; 2] as *const i32, __size_: 2 },
            );
        }
        // Erase first element.
        {
            let mut v: ZoneVector_CopyAssignable = {
                rt::temp!(t_5, [CopyAssignable; 3]);
                let a_6 = t_5.p() as *mut CopyAssignable;
                CopyAssignable::ctor(a_6, 1);
                CopyAssignable::ctor(a_6.add(1), 2);
                CopyAssignable::ctor(a_6.add(2), 3);
                ZoneVector_CopyAssignable::new_initializer_list_CopyAssignable(
                    initializer_list_CopyAssignable { __begin_: t_5.live() as *const CopyAssignable, __size_: 3 },
                    TestWithZone::zone(this as *mut TestWithZone),
                )
            };
            let _v_3 = rt::guard(&raw mut v);
            ZoneVector_CopyAssignable::erase(&raw mut v, ZoneVector_CopyAssignable::begin(&raw mut v));
            Self::CheckConsistency_CopyAssignable(
                this,
                &raw mut v,
                initializer_list_i32 { __begin_: &[2i32, 3] as *const [i32; 2] as *const i32, __size_: 2 },
            );
        }
        // Erase last element.
        {
            let mut v: ZoneVector_CopyAssignable = {
                rt::temp!(t_7, [CopyAssignable; 3]);
                let a_8 = t_7.p() as *mut CopyAssignable;
                CopyAssignable::ctor(a_8, 1);
                CopyAssignable::ctor(a_8.add(1), 2);
                CopyAssignable::ctor(a_8.add(2), 3);
                ZoneVector_CopyAssignable::new_initializer_list_CopyAssignable(
                    initializer_list_CopyAssignable { __begin_: t_7.live() as *const CopyAssignable, __size_: 3 },
                    TestWithZone::zone(this as *mut TestWithZone),
                )
            };
            let _v_4 = rt::guard(&raw mut v);
            ZoneVector_CopyAssignable::erase(&raw mut v, ZoneVector_CopyAssignable::at(&raw mut v, 2));
            Self::CheckConsistency_CopyAssignable(
                this,
                &raw mut v,
                initializer_list_i32 { __begin_: &[1i32, 2] as *const [i32; 2] as *const i32, __size_: 2 },
            );
        }
        // Erase nothing (empty range).
        {
            let mut v: ZoneVector_CopyAssignable = {
                rt::temp!(t_9, [CopyAssignable; 3]);
                let a_10 = t_9.p() as *mut CopyAssignable;
                CopyAssignable::ctor(a_10, 1);
                CopyAssignable::ctor(a_10.add(1), 2);
                CopyAssignable::ctor(a_10.add(2), 3);
                ZoneVector_CopyAssignable::new_initializer_list_CopyAssignable(
                    initializer_list_CopyAssignable { __begin_: t_9.live() as *const CopyAssignable, __size_: 3 },
                    TestWithZone::zone(this as *mut TestWithZone),
                )
            };
            let _v_5 = rt::guard(&raw mut v);
            ZoneVector_CopyAssignable::erase_CopyAssignable_ptr(
                &raw mut v,
                ZoneVector_CopyAssignable::begin(&raw mut v),
                ZoneVector_CopyAssignable::begin(&raw mut v),
            );
            Self::CheckConsistency_CopyAssignable(
                this,
                &raw mut v,
                initializer_list_i32 { __begin_: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size_: 3 },
            );
            ZoneVector_CopyAssignable::erase_CopyAssignable_ptr(
                &raw mut v,
                ZoneVector_CopyAssignable::at(&raw mut v, 1),
                ZoneVector_CopyAssignable::at(&raw mut v, 1),
            );
            Self::CheckConsistency_CopyAssignable(
                this,
                &raw mut v,
                initializer_list_i32 { __begin_: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size_: 3 },
            );
            ZoneVector_CopyAssignable::erase_CopyAssignable_ptr(
                &raw mut v,
                ZoneVector_CopyAssignable::end(&raw mut v),
                ZoneVector_CopyAssignable::end(&raw mut v),
            );
            Self::CheckConsistency_CopyAssignable(
                this,
                &raw mut v,
                initializer_list_i32 { __begin_: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size_: 3 },
            );
        }
        LiveSet_CopyAssignable::CheckEmpty(live_set_CopyAssignable());
    }

    #[inline]
    pub unsafe fn Erase_MoveAssignable(this: *mut Self) {
        // Erase one element.
        {
            let mut v: ZoneVector_MoveAssignable = {
                rt::temp!(t_1, [MoveAssignable; 3]);
                let a_2 = t_1.p() as *mut MoveAssignable;
                MoveAssignable::ctor(a_2, 1);
                MoveAssignable::ctor(a_2.add(1), 2);
                MoveAssignable::ctor(a_2.add(2), 3);
                ZoneVector_MoveAssignable::new_initializer_list_MoveAssignable(
                    initializer_list_MoveAssignable { __begin_: t_1.live() as *const MoveAssignable, __size_: 3 },
                    TestWithZone::zone(this as *mut TestWithZone),
                )
            };
            let _v = rt::guard(&raw mut v);
            ZoneVector_MoveAssignable::erase(&raw mut v, ZoneVector_MoveAssignable::at(&raw mut v, 1));
            Self::CheckConsistency_MoveAssignable(
                this,
                &raw mut v,
                initializer_list_i32 { __begin_: &[1i32, 3] as *const [i32; 2] as *const i32, __size_: 2 },
            );
        }
        // Erase a range.
        {
            let mut v: ZoneVector_MoveAssignable = {
                rt::temp!(t_3, [MoveAssignable; 4]);
                let a_4 = t_3.p() as *mut MoveAssignable;
                MoveAssignable::ctor(a_4, 1);
                MoveAssignable::ctor(a_4.add(1), 2);
                MoveAssignable::ctor(a_4.add(2), 3);
                MoveAssignable::ctor(a_4.add(3), 4);
                ZoneVector_MoveAssignable::new_initializer_list_MoveAssignable(
                    initializer_list_MoveAssignable { __begin_: t_3.live() as *const MoveAssignable, __size_: 4 },
                    TestWithZone::zone(this as *mut TestWithZone),
                )
            };
            let _v_2 = rt::guard(&raw mut v);
            ZoneVector_MoveAssignable::erase_MoveAssignable_ptr(
                &raw mut v,
                ZoneVector_MoveAssignable::at(&raw mut v, 1),
                ZoneVector_MoveAssignable::at(&raw mut v, 3),
            );
            Self::CheckConsistency_MoveAssignable(
                this,
                &raw mut v,
                initializer_list_i32 { __begin_: &[1i32, 4] as *const [i32; 2] as *const i32, __size_: 2 },
            );
        }
        // Erase first element.
        {
            let mut v: ZoneVector_MoveAssignable = {
                rt::temp!(t_5, [MoveAssignable; 3]);
                let a_6 = t_5.p() as *mut MoveAssignable;
                MoveAssignable::ctor(a_6, 1);
                MoveAssignable::ctor(a_6.add(1), 2);
                MoveAssignable::ctor(a_6.add(2), 3);
                ZoneVector_MoveAssignable::new_initializer_list_MoveAssignable(
                    initializer_list_MoveAssignable { __begin_: t_5.live() as *const MoveAssignable, __size_: 3 },
                    TestWithZone::zone(this as *mut TestWithZone),
                )
            };
            let _v_3 = rt::guard(&raw mut v);
            ZoneVector_MoveAssignable::erase(&raw mut v, ZoneVector_MoveAssignable::begin(&raw mut v));
            Self::CheckConsistency_MoveAssignable(
                this,
                &raw mut v,
                initializer_list_i32 { __begin_: &[2i32, 3] as *const [i32; 2] as *const i32, __size_: 2 },
            );
        }
        // Erase last element.
        {
            let mut v: ZoneVector_MoveAssignable = {
                rt::temp!(t_7, [MoveAssignable; 3]);
                let a_8 = t_7.p() as *mut MoveAssignable;
                MoveAssignable::ctor(a_8, 1);
                MoveAssignable::ctor(a_8.add(1), 2);
                MoveAssignable::ctor(a_8.add(2), 3);
                ZoneVector_MoveAssignable::new_initializer_list_MoveAssignable(
                    initializer_list_MoveAssignable { __begin_: t_7.live() as *const MoveAssignable, __size_: 3 },
                    TestWithZone::zone(this as *mut TestWithZone),
                )
            };
            let _v_4 = rt::guard(&raw mut v);
            ZoneVector_MoveAssignable::erase(&raw mut v, ZoneVector_MoveAssignable::at(&raw mut v, 2));
            Self::CheckConsistency_MoveAssignable(
                this,
                &raw mut v,
                initializer_list_i32 { __begin_: &[1i32, 2] as *const [i32; 2] as *const i32, __size_: 2 },
            );
        }
        // Erase nothing (empty range).
        {
            let mut v: ZoneVector_MoveAssignable = {
                rt::temp!(t_9, [MoveAssignable; 3]);
                let a_10 = t_9.p() as *mut MoveAssignable;
                MoveAssignable::ctor(a_10, 1);
                MoveAssignable::ctor(a_10.add(1), 2);
                MoveAssignable::ctor(a_10.add(2), 3);
                ZoneVector_MoveAssignable::new_initializer_list_MoveAssignable(
                    initializer_list_MoveAssignable { __begin_: t_9.live() as *const MoveAssignable, __size_: 3 },
                    TestWithZone::zone(this as *mut TestWithZone),
                )
            };
            let _v_5 = rt::guard(&raw mut v);
            ZoneVector_MoveAssignable::erase_MoveAssignable_ptr(
                &raw mut v,
                ZoneVector_MoveAssignable::begin(&raw mut v),
                ZoneVector_MoveAssignable::begin(&raw mut v),
            );
            Self::CheckConsistency_MoveAssignable(
                this,
                &raw mut v,
                initializer_list_i32 { __begin_: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size_: 3 },
            );
            ZoneVector_MoveAssignable::erase_MoveAssignable_ptr(
                &raw mut v,
                ZoneVector_MoveAssignable::at(&raw mut v, 1),
                ZoneVector_MoveAssignable::at(&raw mut v, 1),
            );
            Self::CheckConsistency_MoveAssignable(
                this,
                &raw mut v,
                initializer_list_i32 { __begin_: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size_: 3 },
            );
            ZoneVector_MoveAssignable::erase_MoveAssignable_ptr(
                &raw mut v,
                ZoneVector_MoveAssignable::end(&raw mut v),
                ZoneVector_MoveAssignable::end(&raw mut v),
            );
            Self::CheckConsistency_MoveAssignable(
                this,
                &raw mut v,
                initializer_list_i32 { __begin_: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size_: 3 },
            );
        }
        LiveSet_MoveAssignable::CheckEmpty(live_set_MoveAssignable());
    }

    #[inline]
    pub unsafe fn Erase_NotAssignable(this: *mut Self) {
        // Erase one element.
        {
            let mut v: ZoneVector_NotAssignable = {
                rt::temp!(t_1, [NotAssignable; 3]);
                let a_2 = t_1.p() as *mut NotAssignable;
                NotAssignable::ctor(a_2, 1);
                NotAssignable::ctor(a_2.add(1), 2);
                NotAssignable::ctor(a_2.add(2), 3);
                ZoneVector_NotAssignable::new_initializer_list_NotAssignable(
                    initializer_list_NotAssignable { __begin_: t_1.live() as *const NotAssignable, __size_: 3 },
                    TestWithZone::zone(this as *mut TestWithZone),
                )
            };
            let _v = rt::guard(&raw mut v);
            ZoneVector_NotAssignable::erase(&raw mut v, ZoneVector_NotAssignable::at(&raw mut v, 1));
            Self::CheckConsistency_NotAssignable(
                this,
                &raw mut v,
                initializer_list_i32 { __begin_: &[1i32, 3] as *const [i32; 2] as *const i32, __size_: 2 },
            );
        }
        // Erase a range.
        {
            let mut v: ZoneVector_NotAssignable = {
                rt::temp!(t_3, [NotAssignable; 4]);
                let a_4 = t_3.p() as *mut NotAssignable;
                NotAssignable::ctor(a_4, 1);
                NotAssignable::ctor(a_4.add(1), 2);
                NotAssignable::ctor(a_4.add(2), 3);
                NotAssignable::ctor(a_4.add(3), 4);
                ZoneVector_NotAssignable::new_initializer_list_NotAssignable(
                    initializer_list_NotAssignable { __begin_: t_3.live() as *const NotAssignable, __size_: 4 },
                    TestWithZone::zone(this as *mut TestWithZone),
                )
            };
            let _v_2 = rt::guard(&raw mut v);
            ZoneVector_NotAssignable::erase_NotAssignable_ptr(
                &raw mut v,
                ZoneVector_NotAssignable::at(&raw mut v, 1),
                ZoneVector_NotAssignable::at(&raw mut v, 3),
            );
            Self::CheckConsistency_NotAssignable(
                this,
                &raw mut v,
                initializer_list_i32 { __begin_: &[1i32, 4] as *const [i32; 2] as *const i32, __size_: 2 },
            );
        }
        // Erase first element.
        {
            let mut v: ZoneVector_NotAssignable = {
                rt::temp!(t_5, [NotAssignable; 3]);
                let a_6 = t_5.p() as *mut NotAssignable;
                NotAssignable::ctor(a_6, 1);
                NotAssignable::ctor(a_6.add(1), 2);
                NotAssignable::ctor(a_6.add(2), 3);
                ZoneVector_NotAssignable::new_initializer_list_NotAssignable(
                    initializer_list_NotAssignable { __begin_: t_5.live() as *const NotAssignable, __size_: 3 },
                    TestWithZone::zone(this as *mut TestWithZone),
                )
            };
            let _v_3 = rt::guard(&raw mut v);
            ZoneVector_NotAssignable::erase(&raw mut v, ZoneVector_NotAssignable::begin(&raw mut v));
            Self::CheckConsistency_NotAssignable(
                this,
                &raw mut v,
                initializer_list_i32 { __begin_: &[2i32, 3] as *const [i32; 2] as *const i32, __size_: 2 },
            );
        }
        // Erase last element.
        {
            let mut v: ZoneVector_NotAssignable = {
                rt::temp!(t_7, [NotAssignable; 3]);
                let a_8 = t_7.p() as *mut NotAssignable;
                NotAssignable::ctor(a_8, 1);
                NotAssignable::ctor(a_8.add(1), 2);
                NotAssignable::ctor(a_8.add(2), 3);
                ZoneVector_NotAssignable::new_initializer_list_NotAssignable(
                    initializer_list_NotAssignable { __begin_: t_7.live() as *const NotAssignable, __size_: 3 },
                    TestWithZone::zone(this as *mut TestWithZone),
                )
            };
            let _v_4 = rt::guard(&raw mut v);
            ZoneVector_NotAssignable::erase(&raw mut v, ZoneVector_NotAssignable::at(&raw mut v, 2));
            Self::CheckConsistency_NotAssignable(
                this,
                &raw mut v,
                initializer_list_i32 { __begin_: &[1i32, 2] as *const [i32; 2] as *const i32, __size_: 2 },
            );
        }
        // Erase nothing (empty range).
        {
            let mut v: ZoneVector_NotAssignable = {
                rt::temp!(t_9, [NotAssignable; 3]);
                let a_10 = t_9.p() as *mut NotAssignable;
                NotAssignable::ctor(a_10, 1);
                NotAssignable::ctor(a_10.add(1), 2);
                NotAssignable::ctor(a_10.add(2), 3);
                ZoneVector_NotAssignable::new_initializer_list_NotAssignable(
                    initializer_list_NotAssignable { __begin_: t_9.live() as *const NotAssignable, __size_: 3 },
                    TestWithZone::zone(this as *mut TestWithZone),
                )
            };
            let _v_5 = rt::guard(&raw mut v);
            ZoneVector_NotAssignable::erase_NotAssignable_ptr(
                &raw mut v,
                ZoneVector_NotAssignable::begin(&raw mut v),
                ZoneVector_NotAssignable::begin(&raw mut v),
            );
            Self::CheckConsistency_NotAssignable(
                this,
                &raw mut v,
                initializer_list_i32 { __begin_: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size_: 3 },
            );
            ZoneVector_NotAssignable::erase_NotAssignable_ptr(
                &raw mut v,
                ZoneVector_NotAssignable::at(&raw mut v, 1),
                ZoneVector_NotAssignable::at(&raw mut v, 1),
            );
            Self::CheckConsistency_NotAssignable(
                this,
                &raw mut v,
                initializer_list_i32 { __begin_: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size_: 3 },
            );
            ZoneVector_NotAssignable::erase_NotAssignable_ptr(
                &raw mut v,
                ZoneVector_NotAssignable::end(&raw mut v),
                ZoneVector_NotAssignable::end(&raw mut v),
            );
            Self::CheckConsistency_NotAssignable(
                this,
                &raw mut v,
                initializer_list_i32 { __begin_: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size_: 3 },
            );
        }
        LiveSet_NotAssignable::CheckEmpty(live_set_NotAssignable());
    }

    #[inline]
    pub unsafe fn Erase_Trivial(this: *mut Self) {
        // Erase one element.
        let mut v = ZoneVector_Trivial::new_initializer_list_Trivial(
            initializer_list_Trivial {
                __begin_: &[Trivial::new(1), Trivial::new(2), Trivial::new(3)] as *const [Trivial; 3] as *const Trivial,
                __size_: 3,
            },
            TestWithZone::zone(this as *mut TestWithZone),
        );
        ZoneVector_Trivial::erase(&raw mut v, ZoneVector_Trivial::at(&raw mut v, 1));
        Self::CheckConsistency_Trivial(
            this,
            &raw mut v,
            initializer_list_i32 { __begin_: &[1i32, 3] as *const [i32; 2] as *const i32, __size_: 2 },
        );
        // Erase a range.
        let mut v = ZoneVector_Trivial::new_initializer_list_Trivial(
            initializer_list_Trivial {
                __begin_: &[Trivial::new(1), Trivial::new(2), Trivial::new(3), Trivial::new(4)] as *const [Trivial; 4]
                    as *const Trivial,
                __size_: 4,
            },
            TestWithZone::zone(this as *mut TestWithZone),
        );
        ZoneVector_Trivial::erase_Trivial_ptr(
            &raw mut v,
            ZoneVector_Trivial::at(&raw mut v, 1),
            ZoneVector_Trivial::at(&raw mut v, 3),
        );
        Self::CheckConsistency_Trivial(
            this,
            &raw mut v,
            initializer_list_i32 { __begin_: &[1i32, 4] as *const [i32; 2] as *const i32, __size_: 2 },
        );
        // Erase first element.
        let mut v = ZoneVector_Trivial::new_initializer_list_Trivial(
            initializer_list_Trivial {
                __begin_: &[Trivial::new(1), Trivial::new(2), Trivial::new(3)] as *const [Trivial; 3] as *const Trivial,
                __size_: 3,
            },
            TestWithZone::zone(this as *mut TestWithZone),
        );
        ZoneVector_Trivial::erase(&raw mut v, ZoneVector_Trivial::begin(&raw mut v));
        Self::CheckConsistency_Trivial(
            this,
            &raw mut v,
            initializer_list_i32 { __begin_: &[2i32, 3] as *const [i32; 2] as *const i32, __size_: 2 },
        );
        // Erase last element.
        let mut v = ZoneVector_Trivial::new_initializer_list_Trivial(
            initializer_list_Trivial {
                __begin_: &[Trivial::new(1), Trivial::new(2), Trivial::new(3)] as *const [Trivial; 3] as *const Trivial,
                __size_: 3,
            },
            TestWithZone::zone(this as *mut TestWithZone),
        );
        ZoneVector_Trivial::erase(&raw mut v, ZoneVector_Trivial::at(&raw mut v, 2));
        Self::CheckConsistency_Trivial(
            this,
            &raw mut v,
            initializer_list_i32 { __begin_: &[1i32, 2] as *const [i32; 2] as *const i32, __size_: 2 },
        );
        // Erase nothing (empty range).
        let mut v = ZoneVector_Trivial::new_initializer_list_Trivial(
            initializer_list_Trivial {
                __begin_: &[Trivial::new(1), Trivial::new(2), Trivial::new(3)] as *const [Trivial; 3] as *const Trivial,
                __size_: 3,
            },
            TestWithZone::zone(this as *mut TestWithZone),
        );
        ZoneVector_Trivial::erase_Trivial_ptr(
            &raw mut v,
            ZoneVector_Trivial::begin(&raw mut v),
            ZoneVector_Trivial::begin(&raw mut v),
        );
        Self::CheckConsistency_Trivial(
            this,
            &raw mut v,
            initializer_list_i32 { __begin_: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size_: 3 },
        );
        ZoneVector_Trivial::erase_Trivial_ptr(
            &raw mut v,
            ZoneVector_Trivial::at(&raw mut v, 1),
            ZoneVector_Trivial::at(&raw mut v, 1),
        );
        Self::CheckConsistency_Trivial(
            this,
            &raw mut v,
            initializer_list_i32 { __begin_: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size_: 3 },
        );
        ZoneVector_Trivial::erase_Trivial_ptr(
            &raw mut v,
            ZoneVector_Trivial::end(&raw mut v),
            ZoneVector_Trivial::end(&raw mut v),
        );
        Self::CheckConsistency_Trivial(
            this,
            &raw mut v,
            initializer_list_i32 { __begin_: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size_: 3 },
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6254);
        string::ctor_0(t_1.p(), c"ZoneVectorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Basic".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/zone/zone-vector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    345,
                );
                t_2.live()
            },
            GetTypeId_ZoneVectorTest(),
            SuiteApiResolver_ZoneVectorTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/zone/zone-vector-unittest.cc".as_ptr(),
                345,
            ),
            SuiteApiResolver_ZoneVectorTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/zone/zone-vector-unittest.cc".as_ptr(),
                345,
            ),
            unique_ptr_6254::release({
                *t_4.p() = make_unique_a2df();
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3734);
        string::ctor_0(t_1.p(), c"ZoneVectorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Assign".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/zone/zone-vector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    352,
                );
                t_2.live()
            },
            GetTypeId_ZoneVectorTest(),
            SuiteApiResolver_ZoneVectorTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/zone/zone-vector-unittest.cc".as_ptr(),
                352,
            ),
            SuiteApiResolver_ZoneVectorTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/zone/zone-vector-unittest.cc".as_ptr(),
                352,
            ),
            unique_ptr_3734::release({
                *t_4.p() = make_unique_b996();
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_d519_ad519);
        string::ctor_0(t_1.p(), c"ZoneVectorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Insert".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/zone/zone-vector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    359,
                );
                t_2.live()
            },
            GetTypeId_ZoneVectorTest(),
            SuiteApiResolver_ZoneVectorTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/zone/zone-vector-unittest.cc".as_ptr(),
                359,
            ),
            SuiteApiResolver_ZoneVectorTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/zone/zone-vector-unittest.cc".as_ptr(),
                359,
            ),
            __Cr_unique_ptr_d519_ad519::release({
                *t_4.p() = make_unique_c00e();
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8b1d);
        string::ctor_0(t_1.p(), c"ZoneVectorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Erase".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/zone/zone-vector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    366,
                );
                t_2.live()
            },
            GetTypeId_ZoneVectorTest(),
            SuiteApiResolver_ZoneVectorTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/zone/zone-vector-unittest.cc".as_ptr(),
                366,
            ),
            SuiteApiResolver_ZoneVectorTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/zone/zone-vector-unittest.cc".as_ptr(),
                366,
            ),
            unique_ptr_8b1d::release({
                *t_4.p() = make_unique_1aa1();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ZoneVectorTest_Erase_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneVectorTest::dtor(this as *mut ZoneVectorTest); }
}
