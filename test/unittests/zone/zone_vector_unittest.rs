// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/zone/zone-vector-unittest.cc

use crate::experimental::fuzztests::modules_fuzztest::AssignMove;
use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::lib::functional::less;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::end;
use crate::lib::memory::{
    UniquePtrZoneVectorTestAssignTest, UniquePtrZoneVectorTestBasicTest, UniquePtrZoneVectorTestEraseTest,
    UniquePtrZoneVectorTestInsertTest, allocator, make_unique, unique_ptr_2,
};
use crate::lib::optional::{
    OptionalCopyAssignable, OptionalMoveAssignable, OptionalNotAssignable, OptionalTrivial, __optional_destruct_base,
};
use crate::lib::set::set;
use crate::lib::string::basic_string;
use crate::lib::tree::{FindEqual, __tree, __tree_node, __tree_node_destructor, ne_tree_const_iterator};
use crate::src::base::logging::{check, check_eq_3, cmp_eq_impl_i32, cmp_eq_impl_i32_usize, v8_fatal};
use crate::src::compiler::turboshaft::instruction_selection_phase::Destroy;
use crate::src::zone::zone_containers::ZoneVector;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_zone_vector_test;
use crate::test_::unittests::test_utils::{WithDefaultPlatformMixinVtable, WithZoneMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveSet<T> {
    pub set: set<*const T, less<*const T>, allocator<*const T>, __tree<*const T, less<*const T>, allocator<*const T>>>,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> LiveSet<T> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        set::<*const T, less<*const T>, allocator<*const T>, __tree<*const T, less<*const T>, allocator<*const T>>>::construct(&raw mut (*this).set);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        set::<*const T, less<*const T>, allocator<*const T>, __tree<*const T, less<*const T>, allocator<*const T>>>::destroy(&raw mut (*this).set);
    }

    #[inline]
    pub unsafe fn add(this: *mut Self, new_entry: *const T)
    where
        unique_ptr_2<
            __tree_node<*const T, *const T>,
            __tree_node_destructor<allocator<__tree_node<*const T, *const T>>>,
        >: rt::Destroy,
        __tree<*const T, less<*const T>, allocator<*const T>>: FindEqual<*const T, (), ()>,
    {
        check!(!Self::contains(this, new_entry), c"!Contains(new_entry)");
        set::<*const T, less<*const T>, allocator<*const T>, __tree<*const T, less<*const T>, allocator<*const T>>>::insert_2(&raw mut (*this).set, &raw const new_entry);
    }

    #[inline]
    pub unsafe fn remove(this: *mut Self, old_entry: *const T)
    where
        __tree<*const T, less<*const T>, allocator<*const T>>: FindEqual<*const T, (), ()>,
    {
        check!(Self::contains(this, old_entry), c"Contains(old_entry)");
        set::<*const T, less<*const T>, allocator<*const T>, __tree<*const T, less<*const T>, allocator<*const T>>>::erase_k::<__tree_node<*const T, *const T>, allocator<__tree_node<*const T, *const T>>>(&raw mut (*this).set, &raw const old_entry);
    }

    #[inline]
    pub unsafe fn check_contains_all(this: *mut Self, vector: *mut ZoneVector<T>)
    where
        __tree<*const T, less<*const T>, allocator<*const T>>: FindEqual<*const T, (), ()>,
    {
        check_eq_3!(ZoneVector::<T>::size(vector), set::<*const T, less<*const T>, allocator<*const T>, __tree<*const T, less<*const T>, allocator<*const T>>>::size(&raw const (*this).set), c"vector.size() == set_.size()");
        let mut m = ZoneVector::<T>::begin(vector) as *const T;
        while m != ZoneVector::<T>::end(vector) as *const T {
            check!(Self::contains(this, m), c"Contains(m)");
            m = m.add(1);
        }
    }

    #[inline]
    pub unsafe fn check_empty(this: *mut Self) {
        let _cmp =
            cmp_eq_impl_i32_usize(
                0,
                set::<
                    *const T,
                    less<*const T>,
                    allocator<*const T>,
                    __tree<*const T, less<*const T>, allocator<*const T>>,
                >::size(&raw const (*this).set),
            );
        rt::check!(_cmp, v8_fatal, c"0 == set_.size()");
    }

    #[inline]
    pub unsafe fn contains(this: *mut Self, entry: *const T) -> bool
    where
        __tree<*const T, less<*const T>, allocator<*const T>>: FindEqual<*const T, (), ()>,
    {
        // std::set::contains is a C++20 extension.
        ne_tree_const_iterator::<*const T, __tree_node<*const T, *const T>>(set::<*const T, less<*const T>, allocator<*const T>, __tree<*const T, less<*const T>, allocator<*const T>>>::find::<__tree_node<*const T, *const T>, (), ()>(&raw mut (*this).set, &raw const entry), set::<*const T, less<*const T>, allocator<*const T>, __tree<*const T, less<*const T>, allocator<*const T>>>::end(&raw mut (*this).set))
    }
}

impl<T: Copy> rt::Destroy for LiveSet<T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut LiveSet<T>) { LiveSet::<T>::destroy(this) }
}

pub unsafe fn live_set_copy_assignable() -> *mut LiveSet<CopyAssignable> {
    if STATIC_LIVE_SET_COPY_ASSIGNABLE_GUARD.begin() {
        LiveSet::<CopyAssignable>::construct(STATIC_LIVE_SET_COPY_ASSIGNABLE.p());
        rt::at_exit!(STATIC_LIVE_SET_COPY_ASSIGNABLE.p());
        STATIC_LIVE_SET_COPY_ASSIGNABLE_GUARD.end();
    }
    STATIC_LIVE_SET_COPY_ASSIGNABLE.p()
}

pub unsafe fn live_set_move_assignable() -> *mut LiveSet<MoveAssignable> {
    if STATIC_LIVE_SET_MOVE_ASSIGNABLE_GUARD.begin() {
        LiveSet::<MoveAssignable>::construct(STATIC_LIVE_SET_MOVE_ASSIGNABLE.p());
        rt::at_exit!(STATIC_LIVE_SET_MOVE_ASSIGNABLE.p());
        STATIC_LIVE_SET_MOVE_ASSIGNABLE_GUARD.end();
    }
    STATIC_LIVE_SET_MOVE_ASSIGNABLE.p()
}

pub unsafe fn live_set_not_assignable() -> *mut LiveSet<NotAssignable> {
    if STATIC_LIVE_SET_NOT_ASSIGNABLE_GUARD.begin() {
        LiveSet::<NotAssignable>::construct(STATIC_LIVE_SET_NOT_ASSIGNABLE.p());
        rt::at_exit!(STATIC_LIVE_SET_NOT_ASSIGNABLE.p());
        STATIC_LIVE_SET_NOT_ASSIGNABLE_GUARD.end();
    }
    STATIC_LIVE_SET_NOT_ASSIGNABLE.p()
}

pub unsafe fn live_set_trivial() -> *mut LiveSetTrivial { STATIC_LIVE_SET_TRIVIAL.p() }

pub static STATIC_LIVE_SET_MOVE_ASSIGNABLE: rt::Global<LiveSet<MoveAssignable>> = rt::Global::zeroed();

pub static STATIC_LIVE_SET_TRIVIAL: rt::Global<LiveSetTrivial> = rt::Global::zeroed();

pub static STATIC_LIVE_SET_NOT_ASSIGNABLE: rt::Global<LiveSet<NotAssignable>> = rt::Global::zeroed();

pub static STATIC_LIVE_SET_COPY_ASSIGNABLE: rt::Global<LiveSet<CopyAssignable>> = rt::Global::zeroed();

pub static STATIC_LIVE_SET_MOVE_ASSIGNABLE_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static STATIC_LIVE_SET_NOT_ASSIGNABLE_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static STATIC_LIVE_SET_COPY_ASSIGNABLE_GUARD: rt::StaticGuard = rt::StaticGuard::new();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Trivial {
    pub id: i32,
}

impl Trivial {
    #[inline]
    pub unsafe fn new(id: i32) -> Self { Self { id } }

    #[inline]
    pub unsafe fn id(self) -> i32 { self.id }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveSetTrivial {
    pub _empty: u8,
}

impl LiveSetTrivial {
    #[inline]
    pub unsafe fn check_contains_all(this: *mut Self, p1: *mut ZoneVector<Trivial>) {}

    #[inline]
    pub unsafe fn check_empty(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyAssignable {
    pub id: i32,
}

impl CopyAssignable {
    #[inline]
    pub unsafe fn construct(this: *mut Self, id: i32) {
        (*this).id = id;
        LiveSet::<Self>::add(live_set_copy_assignable(), this);
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        (*this).id = (*other).id;
        LiveSet::<Self>::add(live_set_copy_assignable(), this);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LiveSet::<Self>::remove(live_set_copy_assignable(), this); }

    #[inline]
    pub unsafe fn id(this: *const Self) -> i32 { (*this).id }
}

impl rt::Destroy for CopyAssignable {
    #[inline(always)]
    unsafe fn destroy(this: *mut CopyAssignable) { CopyAssignable::destroy(this) }
}

impl ConstructCopy<*const CopyAssignable, 0, (), (), (), (), (), (), (), (), (), (), 0> for CopyAssignable {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, other: *const Self) { CopyAssignable::construct_copy(this, other) }
}

impl Destroy for CopyAssignable {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { CopyAssignable::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveAssignable {
    pub id: i32,
}

impl MoveAssignable {
    #[inline]
    pub unsafe fn construct(this: *mut Self, id: i32) {
        (*this).id = id;
        LiveSet::<Self>::add(live_set_move_assignable(), this);
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        (*this).id = (*other).id;
        LiveSet::<Self>::add(live_set_move_assignable(), this);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        (*this).id = (*other).id;
        LiveSet::<Self>::add(live_set_move_assignable(), this);
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        (*this).id = (*other).id;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LiveSet::<Self>::remove(live_set_move_assignable(), this); }

    #[inline]
    pub unsafe fn id(this: *const Self) -> i32 { (*this).id }
}

impl rt::Destroy for MoveAssignable {
    #[inline(always)]
    unsafe fn destroy(this: *mut MoveAssignable) { MoveAssignable::destroy(this) }
}

impl ConstructCopy<*const MoveAssignable, 0, (), (), (), (), (), (), (), (), (), (), 0> for MoveAssignable {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, other: *const Self) { MoveAssignable::construct_copy(this, other) }
}

impl ConstructCopy<*mut MoveAssignable, 0, (), (), (), (), (), (), (), (), (), (), 0> for MoveAssignable {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, other: *mut Self) { MoveAssignable::construct_move(this, other) }
}

impl AssignMove<*mut MoveAssignable, (), ()> for MoveAssignable {
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self { MoveAssignable::assign_move(this, other) }
}

impl Destroy for MoveAssignable {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { MoveAssignable::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NotAssignable {
    pub id: i32,
}

impl NotAssignable {
    #[inline]
    pub unsafe fn construct(this: *mut Self, id: i32) {
        (*this).id = id;
        LiveSet::<Self>::add(live_set_not_assignable(), this);
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        (*this).id = (*other).id;
        LiveSet::<Self>::add(live_set_not_assignable(), this);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LiveSet::<Self>::remove(live_set_not_assignable(), this); }

    #[inline]
    pub unsafe fn id(this: *const Self) -> i32 { (*this).id }
}

impl rt::Destroy for NotAssignable {
    #[inline(always)]
    unsafe fn destroy(this: *mut NotAssignable) { NotAssignable::destroy(this) }
}

impl ConstructCopy<*const NotAssignable, 0, (), (), (), (), (), (), (), (), (), (), 0> for NotAssignable {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, other: *const Self) { NotAssignable::construct_copy(this, other) }
}

impl Destroy for NotAssignable {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { NotAssignable::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneVectorTest {
    pub base: WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
}

impl ZoneVectorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::construct(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
        *(this as *mut *const rt::Table) = &raw const ZONE_VECTOR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::destroy(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
    }

    #[inline]
    pub unsafe fn check_consistency_copy_assignable(
        this: *mut Self,
        vector: *mut ZoneVector<CopyAssignable>,
        ids: initializer_list<i32>,
    ) {
        LiveSet::<CopyAssignable>::check_contains_all(live_set_copy_assignable(), vector);
        check_eq_3!(ZoneVector::<CopyAssignable>::size(vector), ids.size(), c"vector.size() == ids.size()");
        let mut it = ids.begin();
        for i in 0..ids.size() {
            let _cmp = cmp_eq_impl_i32(*it, CopyAssignable::id(ZoneVector::<CopyAssignable>::index(vector, i)));
            it = it.add(1);
            rt::check!(_cmp, v8_fatal, c"*it++ == vector[i].id()");
        }
    }

    #[inline]
    pub unsafe fn check_consistency_move_assignable(
        this: *mut Self,
        vector: *mut ZoneVector<MoveAssignable>,
        ids: initializer_list<i32>,
    ) {
        LiveSet::<MoveAssignable>::check_contains_all(live_set_move_assignable(), vector);
        check_eq_3!(ZoneVector::<MoveAssignable>::size(vector), ids.size(), c"vector.size() == ids.size()");
        let mut it = ids.begin();
        for i in 0..ids.size() {
            let _cmp = cmp_eq_impl_i32(*it, MoveAssignable::id(ZoneVector::<MoveAssignable>::index(vector, i)));
            it = it.add(1);
            rt::check!(_cmp, v8_fatal, c"*it++ == vector[i].id()");
        }
    }

    #[inline]
    pub unsafe fn check_consistency_not_assignable(
        this: *mut Self,
        vector: *mut ZoneVector<NotAssignable>,
        ids: initializer_list<i32>,
    ) {
        LiveSet::<NotAssignable>::check_contains_all(live_set_not_assignable(), vector);
        check_eq_3!(ZoneVector::<NotAssignable>::size(vector), ids.size(), c"vector.size() == ids.size()");
        let mut it = ids.begin();
        for i in 0..ids.size() {
            let _cmp = cmp_eq_impl_i32(*it, NotAssignable::id(ZoneVector::<NotAssignable>::index(vector, i)));
            it = it.add(1);
            rt::check!(_cmp, v8_fatal, c"*it++ == vector[i].id()");
        }
    }

    #[inline]
    pub unsafe fn check_consistency_trivial(
        this: *mut Self,
        vector: *mut ZoneVector<Trivial>,
        ids: initializer_list<i32>,
    ) {
        LiveSetTrivial::check_contains_all(live_set_trivial(), vector);
        check_eq_3!(ZoneVector::<Trivial>::size(vector), ids.size(), c"vector.size() == ids.size()");
        let mut it = ids.begin();
        for i in 0..ids.size() {
            let _cmp = cmp_eq_impl_i32(*it, (*ZoneVector::<Trivial>::index(vector, i)).id());
            it = it.add(1);
            rt::check!(_cmp, v8_fatal, c"*it++ == vector[i].id()");
        }
    }

    #[inline]
    pub unsafe fn basic_copy_assignable(this: *mut Self) {
        {
            // Constructor with definition.
            rt::scoped!(
                ZoneVector<CopyAssignable>,
                v = {
                    rt::temp!(t, CopyAssignable);
                    CopyAssignable::construct(t.p(), 1);
                    ZoneVector::<CopyAssignable>::with_size_and_def_3(
                        1,
                        t.live(),
                        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                        ),
                    )
                }
            );
            Self::check_consistency_copy_assignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin: &[1i32] as *const [i32; 1] as *const i32, __size: 1 },
            );
        }
        LiveSet::<CopyAssignable>::check_empty(live_set_copy_assignable());
        {
            // Constructor with initializer list.
            rt::scoped!(
                ZoneVector<CopyAssignable>,
                v = {
                    rt::temp!(t, [CopyAssignable; 3]);
                    let a = t.p() as *mut CopyAssignable;
                    CopyAssignable::construct(a, 1);
                    CopyAssignable::construct(a.add(1), 2);
                    CopyAssignable::construct(a.add(2), 3);
                    ZoneVector::<CopyAssignable>::with_list_2(
                        initializer_list::<CopyAssignable> { __begin: t.live() as *const CopyAssignable, __size: 3 },
                        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                        ),
                    )
                }
            );
            Self::check_consistency_copy_assignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size: 3 },
            );
        }
        LiveSet::<CopyAssignable>::check_empty(live_set_copy_assignable());
        {
            rt::scoped!(OptionalCopyAssignable, v1 = OptionalCopyAssignable::new());
            {
                rt::temp!(t, [CopyAssignable; 3]);
                let a = t.p() as *mut CopyAssignable;
                CopyAssignable::construct(a, 1);
                CopyAssignable::construct(a.add(1), 2);
                CopyAssignable::construct(a.add(2), 3);
                OptionalCopyAssignable::emplace_with_il(
                    &raw mut v1,
                    initializer_list::<CopyAssignable> { __begin: t.live() as *const CopyAssignable, __size: 3 },
                    &mut WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                        this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                    ),
                );
            }
            Self::check_consistency_copy_assignable(
                this,
                OptionalCopyAssignable::value_mut(&raw mut v1),
                initializer_list::<i32> { __begin: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size: 3 },
            );
            {
                // Copy assignment with growth.
                rt::object!(
                    v2 = ZoneVector::<CopyAssignable>::construct_copy(OptionalCopyAssignable::value_mut(&raw mut v1))
                );
                __optional_destruct_base::<ZoneVector<CopyAssignable>>::reset(
                    &raw mut v1.base.base.base.base.base.base,
                );
                Self::check_consistency_copy_assignable(
                    this,
                    v2,
                    initializer_list::<i32> { __begin: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size: 3 },
                );
            }
            {
                rt::temp!(t, [CopyAssignable; 3]);
                let a = t.p() as *mut CopyAssignable;
                CopyAssignable::construct(a, 1);
                CopyAssignable::construct(a.add(1), 2);
                CopyAssignable::construct(a.add(2), 3);
                OptionalCopyAssignable::emplace_with_il(
                    &raw mut v1,
                    initializer_list::<CopyAssignable> { __begin: t.live() as *const CopyAssignable, __size: 3 },
                    &mut WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                        this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                    ),
                );
            }
            Self::check_consistency_copy_assignable(
                this,
                OptionalCopyAssignable::value_mut(&raw mut v1),
                initializer_list::<i32> { __begin: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size: 3 },
            );
            // Copy assignment without growth.
            rt::scoped!(
                ZoneVector<CopyAssignable>,
                v3 = {
                    rt::temp!(t, [CopyAssignable; 3]);
                    let a = t.p() as *mut CopyAssignable;
                    CopyAssignable::construct(a, 4);
                    CopyAssignable::construct(a.add(1), 5);
                    CopyAssignable::construct(a.add(2), 6);
                    ZoneVector::<CopyAssignable>::with_list_2(
                        initializer_list::<CopyAssignable> { __begin: t.live() as *const CopyAssignable, __size: 3 },
                        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                        ),
                    )
                }
            );
            ZoneVector::<CopyAssignable>::assign_zone_vector_copy_assignable(
                &raw mut v3,
                OptionalCopyAssignable::value_mut(&raw mut v1),
            );
            __optional_destruct_base::<ZoneVector<CopyAssignable>>::reset(&raw mut v1.base.base.base.base.base.base);
            Self::check_consistency_copy_assignable(
                this,
                &raw mut v3,
                initializer_list::<i32> { __begin: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size: 3 },
            );
            // Move assignment.
            {
                rt::object!(v4 = ZoneVector::<CopyAssignable>::construct_move_2(&raw mut v3));
                Self::check_consistency_copy_assignable(
                    this,
                    v4,
                    initializer_list::<i32> { __begin: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size: 3 },
                );
            }
            Self::check_consistency_copy_assignable(this, &raw mut v3, initializer_list::<i32>::new());
        }
        LiveSet::<CopyAssignable>::check_empty(live_set_copy_assignable());
    }

    #[inline]
    pub unsafe fn basic_move_assignable(this: *mut Self) {
        {
            // Constructor with definition.
            rt::scoped!(
                ZoneVector<MoveAssignable>,
                v = {
                    rt::temp!(t, MoveAssignable);
                    MoveAssignable::construct(t.p(), 1);
                    ZoneVector::<MoveAssignable>::with_size_and_def_3(
                        1,
                        t.live(),
                        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                        ),
                    )
                }
            );
            Self::check_consistency_move_assignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin: &[1i32] as *const [i32; 1] as *const i32, __size: 1 },
            );
        }
        LiveSet::<MoveAssignable>::check_empty(live_set_move_assignable());
        {
            // Constructor with initializer list.
            rt::scoped!(
                ZoneVector<MoveAssignable>,
                v = {
                    rt::temp!(t, [MoveAssignable; 3]);
                    let a = t.p() as *mut MoveAssignable;
                    MoveAssignable::construct(a, 1);
                    MoveAssignable::construct(a.add(1), 2);
                    MoveAssignable::construct(a.add(2), 3);
                    ZoneVector::<MoveAssignable>::with_list_2(
                        initializer_list::<MoveAssignable> { __begin: t.live() as *const MoveAssignable, __size: 3 },
                        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                        ),
                    )
                }
            );
            Self::check_consistency_move_assignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size: 3 },
            );
        }
        LiveSet::<MoveAssignable>::check_empty(live_set_move_assignable());
        {
            rt::scoped!(OptionalMoveAssignable, v1 = OptionalMoveAssignable::new());
            {
                rt::temp!(t, [MoveAssignable; 3]);
                let a = t.p() as *mut MoveAssignable;
                MoveAssignable::construct(a, 1);
                MoveAssignable::construct(a.add(1), 2);
                MoveAssignable::construct(a.add(2), 3);
                OptionalMoveAssignable::emplace_with_il(
                    &raw mut v1,
                    initializer_list::<MoveAssignable> { __begin: t.live() as *const MoveAssignable, __size: 3 },
                    &mut WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                        this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                    ),
                );
            }
            Self::check_consistency_move_assignable(
                this,
                OptionalMoveAssignable::value_mut(&raw mut v1),
                initializer_list::<i32> { __begin: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size: 3 },
            );
            {
                // Copy assignment with growth.
                rt::object!(
                    v2 = ZoneVector::<MoveAssignable>::construct_copy(OptionalMoveAssignable::value_mut(&raw mut v1))
                );
                __optional_destruct_base::<ZoneVector<MoveAssignable>>::reset(
                    &raw mut v1.base.base.base.base.base.base,
                );
                Self::check_consistency_move_assignable(
                    this,
                    v2,
                    initializer_list::<i32> { __begin: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size: 3 },
                );
            }
            {
                rt::temp!(t, [MoveAssignable; 3]);
                let a = t.p() as *mut MoveAssignable;
                MoveAssignable::construct(a, 1);
                MoveAssignable::construct(a.add(1), 2);
                MoveAssignable::construct(a.add(2), 3);
                OptionalMoveAssignable::emplace_with_il(
                    &raw mut v1,
                    initializer_list::<MoveAssignable> { __begin: t.live() as *const MoveAssignable, __size: 3 },
                    &mut WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                        this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                    ),
                );
            }
            Self::check_consistency_move_assignable(
                this,
                OptionalMoveAssignable::value_mut(&raw mut v1),
                initializer_list::<i32> { __begin: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size: 3 },
            );
            // Copy assignment without growth.
            rt::scoped!(
                ZoneVector<MoveAssignable>,
                v3 = {
                    rt::temp!(t, [MoveAssignable; 3]);
                    let a = t.p() as *mut MoveAssignable;
                    MoveAssignable::construct(a, 4);
                    MoveAssignable::construct(a.add(1), 5);
                    MoveAssignable::construct(a.add(2), 6);
                    ZoneVector::<MoveAssignable>::with_list_2(
                        initializer_list::<MoveAssignable> { __begin: t.live() as *const MoveAssignable, __size: 3 },
                        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                        ),
                    )
                }
            );
            ZoneVector::<MoveAssignable>::assign_zone_vector_zone_vector(
                &raw mut v3,
                OptionalMoveAssignable::value_mut(&raw mut v1),
            );
            __optional_destruct_base::<ZoneVector<MoveAssignable>>::reset(&raw mut v1.base.base.base.base.base.base);
            Self::check_consistency_move_assignable(
                this,
                &raw mut v3,
                initializer_list::<i32> { __begin: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size: 3 },
            );
            // Move assignment.
            {
                rt::object!(v4 = ZoneVector::<MoveAssignable>::construct_move_2(&raw mut v3));
                Self::check_consistency_move_assignable(
                    this,
                    v4,
                    initializer_list::<i32> { __begin: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size: 3 },
                );
            }
            Self::check_consistency_move_assignable(this, &raw mut v3, initializer_list::<i32>::new());
        }
        LiveSet::<MoveAssignable>::check_empty(live_set_move_assignable());
    }

    #[inline]
    pub unsafe fn basic_not_assignable(this: *mut Self) {
        {
            // Constructor with definition.
            rt::scoped!(
                ZoneVector<NotAssignable>,
                v = {
                    rt::temp!(t, NotAssignable);
                    NotAssignable::construct(t.p(), 1);
                    ZoneVector::<NotAssignable>::with_size_and_def_3(
                        1,
                        t.live(),
                        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                        ),
                    )
                }
            );
            Self::check_consistency_not_assignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin: &[1i32] as *const [i32; 1] as *const i32, __size: 1 },
            );
        }
        LiveSet::<NotAssignable>::check_empty(live_set_not_assignable());
        {
            // Constructor with initializer list.
            rt::scoped!(
                ZoneVector<NotAssignable>,
                v = {
                    rt::temp!(t, [NotAssignable; 3]);
                    let a = t.p() as *mut NotAssignable;
                    NotAssignable::construct(a, 1);
                    NotAssignable::construct(a.add(1), 2);
                    NotAssignable::construct(a.add(2), 3);
                    ZoneVector::<NotAssignable>::with_list_2(
                        initializer_list::<NotAssignable> { __begin: t.live() as *const NotAssignable, __size: 3 },
                        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                        ),
                    )
                }
            );
            Self::check_consistency_not_assignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size: 3 },
            );
        }
        LiveSet::<NotAssignable>::check_empty(live_set_not_assignable());
        {
            rt::scoped!(OptionalNotAssignable, v1 = OptionalNotAssignable::new());
            {
                rt::temp!(t, [NotAssignable; 3]);
                let a = t.p() as *mut NotAssignable;
                NotAssignable::construct(a, 1);
                NotAssignable::construct(a.add(1), 2);
                NotAssignable::construct(a.add(2), 3);
                OptionalNotAssignable::emplace_with_il(
                    &raw mut v1,
                    initializer_list::<NotAssignable> { __begin: t.live() as *const NotAssignable, __size: 3 },
                    &mut WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                        this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                    ),
                );
            }
            Self::check_consistency_not_assignable(
                this,
                OptionalNotAssignable::value_mut(&raw mut v1),
                initializer_list::<i32> { __begin: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size: 3 },
            );
            {
                // Copy assignment with growth.
                rt::object!(
                    v2 = ZoneVector::<NotAssignable>::construct_copy(OptionalNotAssignable::value_mut(&raw mut v1))
                );
                __optional_destruct_base::<ZoneVector<NotAssignable>>::reset(&raw mut v1.base.base.base.base.base.base);
                Self::check_consistency_not_assignable(
                    this,
                    v2,
                    initializer_list::<i32> { __begin: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size: 3 },
                );
            }
            {
                rt::temp!(t, [NotAssignable; 3]);
                let a = t.p() as *mut NotAssignable;
                NotAssignable::construct(a, 1);
                NotAssignable::construct(a.add(1), 2);
                NotAssignable::construct(a.add(2), 3);
                OptionalNotAssignable::emplace_with_il(
                    &raw mut v1,
                    initializer_list::<NotAssignable> { __begin: t.live() as *const NotAssignable, __size: 3 },
                    &mut WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                        this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                    ),
                );
            }
            Self::check_consistency_not_assignable(
                this,
                OptionalNotAssignable::value_mut(&raw mut v1),
                initializer_list::<i32> { __begin: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size: 3 },
            );
            // Copy assignment without growth.
            rt::scoped!(
                ZoneVector<NotAssignable>,
                v3 = {
                    rt::temp!(t, [NotAssignable; 3]);
                    let a = t.p() as *mut NotAssignable;
                    NotAssignable::construct(a, 4);
                    NotAssignable::construct(a.add(1), 5);
                    NotAssignable::construct(a.add(2), 6);
                    ZoneVector::<NotAssignable>::with_list_2(
                        initializer_list::<NotAssignable> { __begin: t.live() as *const NotAssignable, __size: 3 },
                        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                        ),
                    )
                }
            );
            ZoneVector::<NotAssignable>::assign_zone_vector_zone_vector(
                &raw mut v3,
                OptionalNotAssignable::value_mut(&raw mut v1),
            );
            __optional_destruct_base::<ZoneVector<NotAssignable>>::reset(&raw mut v1.base.base.base.base.base.base);
            Self::check_consistency_not_assignable(
                this,
                &raw mut v3,
                initializer_list::<i32> { __begin: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size: 3 },
            );
            // Move assignment.
            {
                rt::object!(v4 = ZoneVector::<NotAssignable>::construct_move_2(&raw mut v3));
                Self::check_consistency_not_assignable(
                    this,
                    v4,
                    initializer_list::<i32> { __begin: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size: 3 },
                );
            }
            Self::check_consistency_not_assignable(this, &raw mut v3, initializer_list::<i32>::new());
        }
        LiveSet::<NotAssignable>::check_empty(live_set_not_assignable());
    }

    #[inline]
    pub unsafe fn basic_trivial(this: *mut Self) {
        // Constructor with definition.
        let mut v = ZoneVector::<Trivial>::with_size_and_def(
            1,
            Trivial::new(1),
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
        );
        Self::check_consistency_trivial(
            this,
            &raw mut v,
            initializer_list::<i32> { __begin: &[1i32] as *const [i32; 1] as *const i32, __size: 1 },
        );
        LiveSetTrivial::check_empty(live_set_trivial());
        // Constructor with initializer list.
        let mut v = ZoneVector::<Trivial>::with_list(
            initializer_list::<Trivial> {
                __begin: &[Trivial::new(1), Trivial::new(2), Trivial::new(3)] as *const [Trivial; 3] as *const Trivial,
                __size: 3,
            },
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
        );
        Self::check_consistency_trivial(
            this,
            &raw mut v,
            initializer_list::<i32> { __begin: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size: 3 },
        );
        LiveSetTrivial::check_empty(live_set_trivial());
        {
            rt::scoped!(OptionalTrivial, v1 = OptionalTrivial::new());
            OptionalTrivial::emplace_with_il_trivial(
                &raw mut v1,
                initializer_list::<Trivial> {
                    __begin: &[Trivial::new(1), Trivial::new(2), Trivial::new(3)] as *const [Trivial; 3]
                        as *const Trivial,
                    __size: 3,
                },
                &mut WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                ),
            );
            Self::check_consistency_trivial(
                this,
                OptionalTrivial::value_mut(&raw mut v1),
                initializer_list::<i32> { __begin: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size: 3 },
            );
            {
                // Copy assignment with growth.
                rt::local!(v2 = ZoneVector::<Trivial>::construct_copy(OptionalTrivial::value_mut(&raw mut v1)));
                __optional_destruct_base::<ZoneVector<Trivial>>::reset_3(&raw mut v1.base.base.base.base.base.base);
                Self::check_consistency_trivial(
                    this,
                    v2,
                    initializer_list::<i32> { __begin: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size: 3 },
                );
            }
            OptionalTrivial::emplace_with_il_trivial(
                &raw mut v1,
                initializer_list::<Trivial> {
                    __begin: &[Trivial::new(1), Trivial::new(2), Trivial::new(3)] as *const [Trivial; 3]
                        as *const Trivial,
                    __size: 3,
                },
                &mut WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                ),
            );
            Self::check_consistency_trivial(
                this,
                OptionalTrivial::value_mut(&raw mut v1),
                initializer_list::<i32> { __begin: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size: 3 },
            );
            // Copy assignment without growth.
            let mut v3 = ZoneVector::<Trivial>::with_list(
                initializer_list::<Trivial> {
                    __begin: &[Trivial::new(4), Trivial::new(5), Trivial::new(6)] as *const [Trivial; 3]
                        as *const Trivial,
                    __size: 3,
                },
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                ),
            );
            ZoneVector::<Trivial>::assign_zone_vector(&raw mut v3, OptionalTrivial::value_mut(&raw mut v1));
            __optional_destruct_base::<ZoneVector<Trivial>>::reset_3(&raw mut v1.base.base.base.base.base.base);
            Self::check_consistency_trivial(
                this,
                &raw mut v3,
                initializer_list::<i32> { __begin: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size: 3 },
            );
            // Move assignment.
            {
                rt::local!(v4 = ZoneVector::<Trivial>::construct_move(&raw mut v3));
                Self::check_consistency_trivial(
                    this,
                    v4,
                    initializer_list::<i32> { __begin: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size: 3 },
                );
            }
            Self::check_consistency_trivial(this, &raw mut v3, initializer_list::<i32>::new());
        }
        LiveSetTrivial::check_empty(live_set_trivial());
    }

    #[inline]
    pub unsafe fn assign_copy_assignable(this: *mut Self) {
        {
            // Assign with sufficient capacity.
            rt::scoped!(
                ZoneVector<CopyAssignable>,
                v = {
                    rt::temp!(t, [CopyAssignable; 3]);
                    let a = t.p() as *mut CopyAssignable;
                    CopyAssignable::construct(a, 1);
                    CopyAssignable::construct(a.add(1), 2);
                    CopyAssignable::construct(a.add(2), 3);
                    ZoneVector::<CopyAssignable>::with_list_2(
                        initializer_list::<CopyAssignable> { __begin: t.live() as *const CopyAssignable, __size: 3 },
                        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                        ),
                    )
                }
            );
            {
                rt::temp!(t, CopyAssignable);
                CopyAssignable::construct(t.p(), 4);
                ZoneVector::<CopyAssignable>::assign(&raw mut v, 2, t.live());
            }
            Self::check_consistency_copy_assignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin: &[4i32, 4] as *const [i32; 2] as *const i32, __size: 2 },
            );
            // This time, capacity > size.
            {
                rt::temp!(t, CopyAssignable);
                CopyAssignable::construct(t.p(), 5);
                ZoneVector::<CopyAssignable>::assign(&raw mut v, 3, t.live());
            }
            Self::check_consistency_copy_assignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin: &[5i32, 5, 5] as *const [i32; 3] as *const i32, __size: 3 },
            );
        }
        {
            // Assign with capacity growth.
            rt::scoped!(
                ZoneVector<CopyAssignable>,
                v = {
                    rt::temp!(t, [CopyAssignable; 1]);
                    CopyAssignable::construct(t.p() as *mut CopyAssignable, 1);
                    ZoneVector::<CopyAssignable>::with_list_2(
                        initializer_list::<CopyAssignable> { __begin: t.live() as *const CopyAssignable, __size: 1 },
                        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                        ),
                    )
                }
            );
            {
                rt::temp!(t, CopyAssignable);
                CopyAssignable::construct(t.p(), 4);
                ZoneVector::<CopyAssignable>::assign(&raw mut v, 2, t.live());
            }
            Self::check_consistency_copy_assignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin: &[4i32, 4] as *const [i32; 2] as *const i32, __size: 2 },
            );
        }
        LiveSet::<CopyAssignable>::check_empty(live_set_copy_assignable());
    }

    #[inline]
    pub unsafe fn assign_move_assignable(this: *mut Self) {
        {
            // Assign with sufficient capacity.
            rt::scoped!(
                ZoneVector<MoveAssignable>,
                v = {
                    rt::temp!(t, [MoveAssignable; 3]);
                    let a = t.p() as *mut MoveAssignable;
                    MoveAssignable::construct(a, 1);
                    MoveAssignable::construct(a.add(1), 2);
                    MoveAssignable::construct(a.add(2), 3);
                    ZoneVector::<MoveAssignable>::with_list_2(
                        initializer_list::<MoveAssignable> { __begin: t.live() as *const MoveAssignable, __size: 3 },
                        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                        ),
                    )
                }
            );
            {
                rt::temp!(t, MoveAssignable);
                MoveAssignable::construct(t.p(), 4);
                ZoneVector::<MoveAssignable>::assign(&raw mut v, 2, t.live());
            }
            Self::check_consistency_move_assignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin: &[4i32, 4] as *const [i32; 2] as *const i32, __size: 2 },
            );
            // This time, capacity > size.
            {
                rt::temp!(t, MoveAssignable);
                MoveAssignable::construct(t.p(), 5);
                ZoneVector::<MoveAssignable>::assign(&raw mut v, 3, t.live());
            }
            Self::check_consistency_move_assignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin: &[5i32, 5, 5] as *const [i32; 3] as *const i32, __size: 3 },
            );
        }
        {
            // Assign with capacity growth.
            rt::scoped!(
                ZoneVector<MoveAssignable>,
                v = {
                    rt::temp!(t, [MoveAssignable; 1]);
                    MoveAssignable::construct(t.p() as *mut MoveAssignable, 1);
                    ZoneVector::<MoveAssignable>::with_list_2(
                        initializer_list::<MoveAssignable> { __begin: t.live() as *const MoveAssignable, __size: 1 },
                        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                        ),
                    )
                }
            );
            {
                rt::temp!(t, MoveAssignable);
                MoveAssignable::construct(t.p(), 4);
                ZoneVector::<MoveAssignable>::assign(&raw mut v, 2, t.live());
            }
            Self::check_consistency_move_assignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin: &[4i32, 4] as *const [i32; 2] as *const i32, __size: 2 },
            );
        }
        LiveSet::<MoveAssignable>::check_empty(live_set_move_assignable());
    }

    #[inline]
    pub unsafe fn assign_not_assignable(this: *mut Self) {
        {
            // Assign with sufficient capacity.
            rt::scoped!(
                ZoneVector<NotAssignable>,
                v = {
                    rt::temp!(t, [NotAssignable; 3]);
                    let a = t.p() as *mut NotAssignable;
                    NotAssignable::construct(a, 1);
                    NotAssignable::construct(a.add(1), 2);
                    NotAssignable::construct(a.add(2), 3);
                    ZoneVector::<NotAssignable>::with_list_2(
                        initializer_list::<NotAssignable> { __begin: t.live() as *const NotAssignable, __size: 3 },
                        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                        ),
                    )
                }
            );
            {
                rt::temp!(t, NotAssignable);
                NotAssignable::construct(t.p(), 4);
                ZoneVector::<NotAssignable>::assign(&raw mut v, 2, t.live());
            }
            Self::check_consistency_not_assignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin: &[4i32, 4] as *const [i32; 2] as *const i32, __size: 2 },
            );
            // This time, capacity > size.
            {
                rt::temp!(t, NotAssignable);
                NotAssignable::construct(t.p(), 5);
                ZoneVector::<NotAssignable>::assign(&raw mut v, 3, t.live());
            }
            Self::check_consistency_not_assignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin: &[5i32, 5, 5] as *const [i32; 3] as *const i32, __size: 3 },
            );
        }
        {
            // Assign with capacity growth.
            rt::scoped!(
                ZoneVector<NotAssignable>,
                v = {
                    rt::temp!(t, [NotAssignable; 1]);
                    NotAssignable::construct(t.p() as *mut NotAssignable, 1);
                    ZoneVector::<NotAssignable>::with_list_2(
                        initializer_list::<NotAssignable> { __begin: t.live() as *const NotAssignable, __size: 1 },
                        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                        ),
                    )
                }
            );
            {
                rt::temp!(t, NotAssignable);
                NotAssignable::construct(t.p(), 4);
                ZoneVector::<NotAssignable>::assign(&raw mut v, 2, t.live());
            }
            Self::check_consistency_not_assignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin: &[4i32, 4] as *const [i32; 2] as *const i32, __size: 2 },
            );
        }
        LiveSet::<NotAssignable>::check_empty(live_set_not_assignable());
    }

    #[inline]
    pub unsafe fn assign_trivial(this: *mut Self) {
        // Assign with sufficient capacity.
        let mut v = ZoneVector::<Trivial>::with_list(
            initializer_list::<Trivial> {
                __begin: &[Trivial::new(1), Trivial::new(2), Trivial::new(3)] as *const [Trivial; 3] as *const Trivial,
                __size: 3,
            },
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
        );
        ZoneVector::<Trivial>::assign_usize(&raw mut v, 2, &Trivial::new(4));
        Self::check_consistency_trivial(
            this,
            &raw mut v,
            initializer_list::<i32> { __begin: &[4i32, 4] as *const [i32; 2] as *const i32, __size: 2 },
        );
        // This time, capacity > size.
        ZoneVector::<Trivial>::assign_usize(&raw mut v, 3, &Trivial::new(5));
        Self::check_consistency_trivial(
            this,
            &raw mut v,
            initializer_list::<i32> { __begin: &[5i32, 5, 5] as *const [i32; 3] as *const i32, __size: 3 },
        );
        // Assign with capacity growth.
        let mut v = ZoneVector::<Trivial>::with_list(
            initializer_list::<Trivial> {
                __begin: &[Trivial::new(1)] as *const [Trivial; 1] as *const Trivial,
                __size: 1,
            },
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
        );
        ZoneVector::<Trivial>::assign_usize(&raw mut v, 2, &Trivial::new(4));
        Self::check_consistency_trivial(
            this,
            &raw mut v,
            initializer_list::<i32> { __begin: &[4i32, 4] as *const [i32; 2] as *const i32, __size: 2 },
        );
        LiveSetTrivial::check_empty(live_set_trivial());
    }

    #[inline]
    pub unsafe fn insert_copy_assignable(this: *mut Self) {
        // Check that we can insert (by iterator) in the right positions.
        {
            rt::scoped!(
                ZoneVector<CopyAssignable>,
                v = {
                    rt::temp!(t, [CopyAssignable; 2]);
                    let a = t.p() as *mut CopyAssignable;
                    CopyAssignable::construct(a, 2);
                    CopyAssignable::construct(a.add(1), 4);
                    ZoneVector::<CopyAssignable>::with_list_2(
                        initializer_list::<CopyAssignable> { __begin: t.live() as *const CopyAssignable, __size: 2 },
                        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                        ),
                    )
                }
            );
            {
                let mut src1 = rt::room!([CopyAssignable; 1]);
                CopyAssignable::construct(&raw mut src1 as *mut CopyAssignable, 1);
                let _src1 = rt::guard(&raw mut src1);
                let mut src3 = rt::room!([CopyAssignable; 1]);
                CopyAssignable::construct(&raw mut src3 as *mut CopyAssignable, 3);
                let _src3 = rt::guard(&raw mut src3);
                let mut src5 = rt::room!([CopyAssignable; 1]);
                CopyAssignable::construct(&raw mut src5 as *mut CopyAssignable, 5);
                let _src5 = rt::guard(&raw mut src5);
                ZoneVector::<CopyAssignable>::insert(
                    &raw mut v,
                    ZoneVector::<CopyAssignable>::at(&raw mut v, 0),
                    &raw mut src1 as *mut CopyAssignable,
                    end::<CopyAssignable, 1>(&raw mut src1),
                );
                ZoneVector::<CopyAssignable>::insert(
                    &raw mut v,
                    ZoneVector::<CopyAssignable>::at(&raw mut v, 2),
                    &raw mut src3 as *mut CopyAssignable,
                    end::<CopyAssignable, 1>(&raw mut src3),
                );
                ZoneVector::<CopyAssignable>::insert(
                    &raw mut v,
                    ZoneVector::<CopyAssignable>::end(&raw mut v),
                    &raw mut src5 as *mut CopyAssignable,
                    end::<CopyAssignable, 1>(&raw mut src5),
                );
            }
            Self::check_consistency_copy_assignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin: &[1i32, 2, 3, 4, 5] as *const [i32; 5] as *const i32, __size: 5 },
            );
        }
        // Check that we can insert (by count) in the right positions.
        {
            rt::scoped!(
                ZoneVector<CopyAssignable>,
                v = {
                    rt::temp!(t, [CopyAssignable; 2]);
                    let a = t.p() as *mut CopyAssignable;
                    CopyAssignable::construct(a, 2);
                    CopyAssignable::construct(a.add(1), 4);
                    ZoneVector::<CopyAssignable>::with_list_2(
                        initializer_list::<CopyAssignable> { __begin: t.live() as *const CopyAssignable, __size: 2 },
                        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                        ),
                    )
                }
            );
            {
                rt::temp!(t, CopyAssignable);
                ZoneVector::<CopyAssignable>::insert_ptr_ptr(
                    &raw mut v,
                    ZoneVector::<CopyAssignable>::at(&raw mut v, 0),
                    1,
                    {
                        CopyAssignable::construct(t.p(), 1);
                        t.live()
                    },
                );
            }
            {
                rt::temp!(t, CopyAssignable);
                ZoneVector::<CopyAssignable>::insert_ptr_ptr(
                    &raw mut v,
                    ZoneVector::<CopyAssignable>::at(&raw mut v, 2),
                    1,
                    {
                        CopyAssignable::construct(t.p(), 3);
                        t.live()
                    },
                );
            }
            {
                rt::temp!(t, CopyAssignable);
                ZoneVector::<CopyAssignable>::insert_ptr_ptr(
                    &raw mut v,
                    ZoneVector::<CopyAssignable>::end(&raw mut v),
                    1,
                    {
                        CopyAssignable::construct(t.p(), 5);
                        t.live()
                    },
                );
            }
            Self::check_consistency_copy_assignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin: &[1i32, 2, 3, 4, 5] as *const [i32; 5] as *const i32, __size: 5 },
            );
        }
        // Test the "insufficient capacity" case in PrepareForInsertion.
        {
            rt::scoped!(
                ZoneVector<CopyAssignable>,
                v = ZoneVector::<CopyAssignable>::new(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
                ))
            );
            let _cmp = cmp_eq_impl_i32_usize(0, ZoneVector::<CopyAssignable>::capacity(&raw const v));
            rt::check!(_cmp, v8_fatal, c"0 == v.capacity()");
            {
                rt::temp!(t, CopyAssignable);
                ZoneVector::<CopyAssignable>::insert_ptr_ptr(
                    &raw mut v,
                    ZoneVector::<CopyAssignable>::begin(&raw mut v),
                    1,
                    {
                        CopyAssignable::construct(t.p(), 5);
                        t.live()
                    },
                );
            }
            Self::check_consistency_copy_assignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin: &[5i32] as *const [i32; 1] as *const i32, __size: 1 },
            );
            {
                let mut src = rt::room!([CopyAssignable; 4]);
                CopyAssignable::construct(&raw mut src as *mut CopyAssignable, 1);
                CopyAssignable::construct((&raw mut src as *mut CopyAssignable).add(1), 2);
                CopyAssignable::construct((&raw mut src as *mut CopyAssignable).add(2), 3);
                CopyAssignable::construct((&raw mut src as *mut CopyAssignable).add(3), 4);
                let _src = rt::guard(&raw mut src);
                ZoneVector::<CopyAssignable>::insert(
                    &raw mut v,
                    ZoneVector::<CopyAssignable>::begin(&raw mut v),
                    &raw mut src as *mut CopyAssignable,
                    end::<CopyAssignable, 4>(&raw mut src),
                );
            }
            Self::check_consistency_copy_assignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin: &[1i32, 2, 3, 4, 5] as *const [i32; 5] as *const i32, __size: 5 },
            );
        }
        // Test "case 1" of sufficient capacity in PrepareForInsertion.
        {
            rt::scoped!(
                ZoneVector<CopyAssignable>,
                v = {
                    rt::temp!(t, [CopyAssignable; 5]);
                    let a = t.p() as *mut CopyAssignable;
                    CopyAssignable::construct(a, 1);
                    CopyAssignable::construct(a.add(1), 2);
                    CopyAssignable::construct(a.add(2), 3);
                    CopyAssignable::construct(a.add(3), 4);
                    CopyAssignable::construct(a.add(4), 5);
                    ZoneVector::<CopyAssignable>::with_list_2(
                        initializer_list::<CopyAssignable> { __begin: t.live() as *const CopyAssignable, __size: 5 },
                        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                        ),
                    )
                }
            );
            ZoneVector::<CopyAssignable>::reserve_4(&raw mut v, 10);
            let _cmp = cmp_eq_impl_i32_usize(10, ZoneVector::<CopyAssignable>::capacity(&raw const v));
            rt::check!(_cmp, v8_fatal, c"10 == v.capacity()");
            Self::check_consistency_copy_assignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin: &[1i32, 2, 3, 4, 5] as *const [i32; 5] as *const i32, __size: 5 },
            );
            {
                let mut src = rt::room!([CopyAssignable; 4]);
                CopyAssignable::construct(&raw mut src as *mut CopyAssignable, 11);
                CopyAssignable::construct((&raw mut src as *mut CopyAssignable).add(1), 12);
                CopyAssignable::construct((&raw mut src as *mut CopyAssignable).add(2), 13);
                CopyAssignable::construct((&raw mut src as *mut CopyAssignable).add(3), 14);
                let _src = rt::guard(&raw mut src);
                ZoneVector::<CopyAssignable>::insert(
                    &raw mut v,
                    ZoneVector::<CopyAssignable>::at(&raw mut v, 3),
                    &raw mut src as *mut CopyAssignable,
                    end::<CopyAssignable, 4>(&raw mut src),
                );
            }
            Self::check_consistency_copy_assignable(
                this,
                &raw mut v,
                initializer_list::<i32> {
                    __begin: &[1i32, 2, 3, 11, 12, 13, 14, 4, 5] as *const [i32; 9] as *const i32,
                    __size: 9,
                },
            );
        }
        // Test "case 2" of sufficient capacity in PrepareForInsertion.
        {
            rt::scoped!(
                ZoneVector<CopyAssignable>,
                v = {
                    rt::temp!(t, [CopyAssignable; 5]);
                    let a = t.p() as *mut CopyAssignable;
                    CopyAssignable::construct(a, 1);
                    CopyAssignable::construct(a.add(1), 2);
                    CopyAssignable::construct(a.add(2), 3);
                    CopyAssignable::construct(a.add(3), 4);
                    CopyAssignable::construct(a.add(4), 5);
                    ZoneVector::<CopyAssignable>::with_list_2(
                        initializer_list::<CopyAssignable> { __begin: t.live() as *const CopyAssignable, __size: 5 },
                        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                        ),
                    )
                }
            );
            ZoneVector::<CopyAssignable>::reserve_4(&raw mut v, 10);
            {
                let mut src = rt::room!([CopyAssignable; 2]);
                CopyAssignable::construct(&raw mut src as *mut CopyAssignable, 11);
                CopyAssignable::construct((&raw mut src as *mut CopyAssignable).add(1), 12);
                let _src = rt::guard(&raw mut src);
                ZoneVector::<CopyAssignable>::insert(
                    &raw mut v,
                    ZoneVector::<CopyAssignable>::at(&raw mut v, 2),
                    &raw mut src as *mut CopyAssignable,
                    end::<CopyAssignable, 2>(&raw mut src),
                );
            }
            Self::check_consistency_copy_assignable(
                this,
                &raw mut v,
                initializer_list::<i32> {
                    __begin: &[1i32, 2, 11, 12, 3, 4, 5] as *const [i32; 7] as *const i32,
                    __size: 7,
                },
            );
        }
        LiveSet::<CopyAssignable>::check_empty(live_set_copy_assignable());
        // For good measure, test the edge case where we're inserting exactly
        // as many elements as we're moving.
        {
            rt::scoped!(
                ZoneVector<CopyAssignable>,
                v = {
                    rt::temp!(t, [CopyAssignable; 4]);
                    let a = t.p() as *mut CopyAssignable;
                    CopyAssignable::construct(a, 1);
                    CopyAssignable::construct(a.add(1), 2);
                    CopyAssignable::construct(a.add(2), 3);
                    CopyAssignable::construct(a.add(3), 4);
                    ZoneVector::<CopyAssignable>::with_list_2(
                        initializer_list::<CopyAssignable> { __begin: t.live() as *const CopyAssignable, __size: 4 },
                        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                        ),
                    )
                }
            );
            ZoneVector::<CopyAssignable>::reserve_4(&raw mut v, 10);
            {
                let mut src = rt::room!([CopyAssignable; 2]);
                CopyAssignable::construct(&raw mut src as *mut CopyAssignable, 11);
                CopyAssignable::construct((&raw mut src as *mut CopyAssignable).add(1), 12);
                let _src = rt::guard(&raw mut src);
                ZoneVector::<CopyAssignable>::insert(
                    &raw mut v,
                    ZoneVector::<CopyAssignable>::at(&raw mut v, 2),
                    &raw mut src as *mut CopyAssignable,
                    end::<CopyAssignable, 2>(&raw mut src),
                );
            }
        }
    }

    #[inline]
    pub unsafe fn insert_move_assignable(this: *mut Self) {
        // Check that we can insert (by iterator) in the right positions.
        {
            rt::scoped!(
                ZoneVector<MoveAssignable>,
                v = {
                    rt::temp!(t, [MoveAssignable; 2]);
                    let a = t.p() as *mut MoveAssignable;
                    MoveAssignable::construct(a, 2);
                    MoveAssignable::construct(a.add(1), 4);
                    ZoneVector::<MoveAssignable>::with_list_2(
                        initializer_list::<MoveAssignable> { __begin: t.live() as *const MoveAssignable, __size: 2 },
                        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                        ),
                    )
                }
            );
            {
                let mut src1 = rt::room!([MoveAssignable; 1]);
                MoveAssignable::construct(&raw mut src1 as *mut MoveAssignable, 1);
                let _src1 = rt::guard(&raw mut src1);
                let mut src3 = rt::room!([MoveAssignable; 1]);
                MoveAssignable::construct(&raw mut src3 as *mut MoveAssignable, 3);
                let _src3 = rt::guard(&raw mut src3);
                let mut src5 = rt::room!([MoveAssignable; 1]);
                MoveAssignable::construct(&raw mut src5 as *mut MoveAssignable, 5);
                let _src5 = rt::guard(&raw mut src5);
                ZoneVector::<MoveAssignable>::insert(
                    &raw mut v,
                    ZoneVector::<MoveAssignable>::at(&raw mut v, 0),
                    &raw mut src1 as *mut MoveAssignable,
                    end::<MoveAssignable, 1>(&raw mut src1),
                );
                ZoneVector::<MoveAssignable>::insert(
                    &raw mut v,
                    ZoneVector::<MoveAssignable>::at(&raw mut v, 2),
                    &raw mut src3 as *mut MoveAssignable,
                    end::<MoveAssignable, 1>(&raw mut src3),
                );
                ZoneVector::<MoveAssignable>::insert(
                    &raw mut v,
                    ZoneVector::<MoveAssignable>::end(&raw mut v),
                    &raw mut src5 as *mut MoveAssignable,
                    end::<MoveAssignable, 1>(&raw mut src5),
                );
            }
            Self::check_consistency_move_assignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin: &[1i32, 2, 3, 4, 5] as *const [i32; 5] as *const i32, __size: 5 },
            );
        }
        // Check that we can insert (by count) in the right positions.
        {
            rt::scoped!(
                ZoneVector<MoveAssignable>,
                v = {
                    rt::temp!(t, [MoveAssignable; 2]);
                    let a = t.p() as *mut MoveAssignable;
                    MoveAssignable::construct(a, 2);
                    MoveAssignable::construct(a.add(1), 4);
                    ZoneVector::<MoveAssignable>::with_list_2(
                        initializer_list::<MoveAssignable> { __begin: t.live() as *const MoveAssignable, __size: 2 },
                        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                        ),
                    )
                }
            );
            {
                rt::temp!(t, MoveAssignable);
                ZoneVector::<MoveAssignable>::insert_ptr_ptr(
                    &raw mut v,
                    ZoneVector::<MoveAssignable>::at(&raw mut v, 0),
                    1,
                    {
                        MoveAssignable::construct(t.p(), 1);
                        t.live()
                    },
                );
            }
            {
                rt::temp!(t, MoveAssignable);
                ZoneVector::<MoveAssignable>::insert_ptr_ptr(
                    &raw mut v,
                    ZoneVector::<MoveAssignable>::at(&raw mut v, 2),
                    1,
                    {
                        MoveAssignable::construct(t.p(), 3);
                        t.live()
                    },
                );
            }
            {
                rt::temp!(t, MoveAssignable);
                ZoneVector::<MoveAssignable>::insert_ptr_ptr(
                    &raw mut v,
                    ZoneVector::<MoveAssignable>::end(&raw mut v),
                    1,
                    {
                        MoveAssignable::construct(t.p(), 5);
                        t.live()
                    },
                );
            }
            Self::check_consistency_move_assignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin: &[1i32, 2, 3, 4, 5] as *const [i32; 5] as *const i32, __size: 5 },
            );
        }
        // Test the "insufficient capacity" case in PrepareForInsertion.
        {
            rt::scoped!(
                ZoneVector<MoveAssignable>,
                v = ZoneVector::<MoveAssignable>::new(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
                ))
            );
            let _cmp = cmp_eq_impl_i32_usize(0, ZoneVector::<MoveAssignable>::capacity(&raw const v));
            rt::check!(_cmp, v8_fatal, c"0 == v.capacity()");
            {
                rt::temp!(t, MoveAssignable);
                ZoneVector::<MoveAssignable>::insert_ptr_ptr(
                    &raw mut v,
                    ZoneVector::<MoveAssignable>::begin(&raw mut v),
                    1,
                    {
                        MoveAssignable::construct(t.p(), 5);
                        t.live()
                    },
                );
            }
            Self::check_consistency_move_assignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin: &[5i32] as *const [i32; 1] as *const i32, __size: 1 },
            );
            {
                let mut src = rt::room!([MoveAssignable; 4]);
                MoveAssignable::construct(&raw mut src as *mut MoveAssignable, 1);
                MoveAssignable::construct((&raw mut src as *mut MoveAssignable).add(1), 2);
                MoveAssignable::construct((&raw mut src as *mut MoveAssignable).add(2), 3);
                MoveAssignable::construct((&raw mut src as *mut MoveAssignable).add(3), 4);
                let _src = rt::guard(&raw mut src);
                ZoneVector::<MoveAssignable>::insert(
                    &raw mut v,
                    ZoneVector::<MoveAssignable>::begin(&raw mut v),
                    &raw mut src as *mut MoveAssignable,
                    end::<MoveAssignable, 4>(&raw mut src),
                );
            }
            Self::check_consistency_move_assignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin: &[1i32, 2, 3, 4, 5] as *const [i32; 5] as *const i32, __size: 5 },
            );
        }
        // Test "case 1" of sufficient capacity in PrepareForInsertion.
        {
            rt::scoped!(
                ZoneVector<MoveAssignable>,
                v = {
                    rt::temp!(t, [MoveAssignable; 5]);
                    let a = t.p() as *mut MoveAssignable;
                    MoveAssignable::construct(a, 1);
                    MoveAssignable::construct(a.add(1), 2);
                    MoveAssignable::construct(a.add(2), 3);
                    MoveAssignable::construct(a.add(3), 4);
                    MoveAssignable::construct(a.add(4), 5);
                    ZoneVector::<MoveAssignable>::with_list_2(
                        initializer_list::<MoveAssignable> { __begin: t.live() as *const MoveAssignable, __size: 5 },
                        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                        ),
                    )
                }
            );
            ZoneVector::<MoveAssignable>::reserve_4(&raw mut v, 10);
            let _cmp = cmp_eq_impl_i32_usize(10, ZoneVector::<MoveAssignable>::capacity(&raw const v));
            rt::check!(_cmp, v8_fatal, c"10 == v.capacity()");
            Self::check_consistency_move_assignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin: &[1i32, 2, 3, 4, 5] as *const [i32; 5] as *const i32, __size: 5 },
            );
            {
                let mut src = rt::room!([MoveAssignable; 4]);
                MoveAssignable::construct(&raw mut src as *mut MoveAssignable, 11);
                MoveAssignable::construct((&raw mut src as *mut MoveAssignable).add(1), 12);
                MoveAssignable::construct((&raw mut src as *mut MoveAssignable).add(2), 13);
                MoveAssignable::construct((&raw mut src as *mut MoveAssignable).add(3), 14);
                let _src = rt::guard(&raw mut src);
                ZoneVector::<MoveAssignable>::insert(
                    &raw mut v,
                    ZoneVector::<MoveAssignable>::at(&raw mut v, 3),
                    &raw mut src as *mut MoveAssignable,
                    end::<MoveAssignable, 4>(&raw mut src),
                );
            }
            Self::check_consistency_move_assignable(
                this,
                &raw mut v,
                initializer_list::<i32> {
                    __begin: &[1i32, 2, 3, 11, 12, 13, 14, 4, 5] as *const [i32; 9] as *const i32,
                    __size: 9,
                },
            );
        }
        // Test "case 2" of sufficient capacity in PrepareForInsertion.
        {
            rt::scoped!(
                ZoneVector<MoveAssignable>,
                v = {
                    rt::temp!(t, [MoveAssignable; 5]);
                    let a = t.p() as *mut MoveAssignable;
                    MoveAssignable::construct(a, 1);
                    MoveAssignable::construct(a.add(1), 2);
                    MoveAssignable::construct(a.add(2), 3);
                    MoveAssignable::construct(a.add(3), 4);
                    MoveAssignable::construct(a.add(4), 5);
                    ZoneVector::<MoveAssignable>::with_list_2(
                        initializer_list::<MoveAssignable> { __begin: t.live() as *const MoveAssignable, __size: 5 },
                        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                        ),
                    )
                }
            );
            ZoneVector::<MoveAssignable>::reserve_4(&raw mut v, 10);
            {
                let mut src = rt::room!([MoveAssignable; 2]);
                MoveAssignable::construct(&raw mut src as *mut MoveAssignable, 11);
                MoveAssignable::construct((&raw mut src as *mut MoveAssignable).add(1), 12);
                let _src = rt::guard(&raw mut src);
                ZoneVector::<MoveAssignable>::insert(
                    &raw mut v,
                    ZoneVector::<MoveAssignable>::at(&raw mut v, 2),
                    &raw mut src as *mut MoveAssignable,
                    end::<MoveAssignable, 2>(&raw mut src),
                );
            }
            Self::check_consistency_move_assignable(
                this,
                &raw mut v,
                initializer_list::<i32> {
                    __begin: &[1i32, 2, 11, 12, 3, 4, 5] as *const [i32; 7] as *const i32,
                    __size: 7,
                },
            );
        }
        LiveSet::<MoveAssignable>::check_empty(live_set_move_assignable());
        // For good measure, test the edge case where we're inserting exactly
        // as many elements as we're moving.
        {
            rt::scoped!(
                ZoneVector<MoveAssignable>,
                v = {
                    rt::temp!(t, [MoveAssignable; 4]);
                    let a = t.p() as *mut MoveAssignable;
                    MoveAssignable::construct(a, 1);
                    MoveAssignable::construct(a.add(1), 2);
                    MoveAssignable::construct(a.add(2), 3);
                    MoveAssignable::construct(a.add(3), 4);
                    ZoneVector::<MoveAssignable>::with_list_2(
                        initializer_list::<MoveAssignable> { __begin: t.live() as *const MoveAssignable, __size: 4 },
                        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                        ),
                    )
                }
            );
            ZoneVector::<MoveAssignable>::reserve_4(&raw mut v, 10);
            {
                let mut src = rt::room!([MoveAssignable; 2]);
                MoveAssignable::construct(&raw mut src as *mut MoveAssignable, 11);
                MoveAssignable::construct((&raw mut src as *mut MoveAssignable).add(1), 12);
                let _src = rt::guard(&raw mut src);
                ZoneVector::<MoveAssignable>::insert(
                    &raw mut v,
                    ZoneVector::<MoveAssignable>::at(&raw mut v, 2),
                    &raw mut src as *mut MoveAssignable,
                    end::<MoveAssignable, 2>(&raw mut src),
                );
            }
        }
    }

    #[inline]
    pub unsafe fn insert_not_assignable(this: *mut Self) {
        // Check that we can insert (by iterator) in the right positions.
        {
            rt::scoped!(
                ZoneVector<NotAssignable>,
                v = {
                    rt::temp!(t, [NotAssignable; 2]);
                    let a = t.p() as *mut NotAssignable;
                    NotAssignable::construct(a, 2);
                    NotAssignable::construct(a.add(1), 4);
                    ZoneVector::<NotAssignable>::with_list_2(
                        initializer_list::<NotAssignable> { __begin: t.live() as *const NotAssignable, __size: 2 },
                        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                        ),
                    )
                }
            );
            {
                let mut src1 = rt::room!([NotAssignable; 1]);
                NotAssignable::construct(&raw mut src1 as *mut NotAssignable, 1);
                let _src1 = rt::guard(&raw mut src1);
                let mut src3 = rt::room!([NotAssignable; 1]);
                NotAssignable::construct(&raw mut src3 as *mut NotAssignable, 3);
                let _src3 = rt::guard(&raw mut src3);
                let mut src5 = rt::room!([NotAssignable; 1]);
                NotAssignable::construct(&raw mut src5 as *mut NotAssignable, 5);
                let _src5 = rt::guard(&raw mut src5);
                ZoneVector::<NotAssignable>::insert(
                    &raw mut v,
                    ZoneVector::<NotAssignable>::at(&raw mut v, 0),
                    &raw mut src1 as *mut NotAssignable,
                    end::<NotAssignable, 1>(&raw mut src1),
                );
                ZoneVector::<NotAssignable>::insert(
                    &raw mut v,
                    ZoneVector::<NotAssignable>::at(&raw mut v, 2),
                    &raw mut src3 as *mut NotAssignable,
                    end::<NotAssignable, 1>(&raw mut src3),
                );
                ZoneVector::<NotAssignable>::insert(
                    &raw mut v,
                    ZoneVector::<NotAssignable>::end(&raw mut v),
                    &raw mut src5 as *mut NotAssignable,
                    end::<NotAssignable, 1>(&raw mut src5),
                );
            }
            Self::check_consistency_not_assignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin: &[1i32, 2, 3, 4, 5] as *const [i32; 5] as *const i32, __size: 5 },
            );
        }
        // Check that we can insert (by count) in the right positions.
        {
            rt::scoped!(
                ZoneVector<NotAssignable>,
                v = {
                    rt::temp!(t, [NotAssignable; 2]);
                    let a = t.p() as *mut NotAssignable;
                    NotAssignable::construct(a, 2);
                    NotAssignable::construct(a.add(1), 4);
                    ZoneVector::<NotAssignable>::with_list_2(
                        initializer_list::<NotAssignable> { __begin: t.live() as *const NotAssignable, __size: 2 },
                        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                        ),
                    )
                }
            );
            {
                rt::temp!(t, NotAssignable);
                ZoneVector::<NotAssignable>::insert_ptr_ptr(
                    &raw mut v,
                    ZoneVector::<NotAssignable>::at(&raw mut v, 0),
                    1,
                    {
                        NotAssignable::construct(t.p(), 1);
                        t.live()
                    },
                );
            }
            {
                rt::temp!(t, NotAssignable);
                ZoneVector::<NotAssignable>::insert_ptr_ptr(
                    &raw mut v,
                    ZoneVector::<NotAssignable>::at(&raw mut v, 2),
                    1,
                    {
                        NotAssignable::construct(t.p(), 3);
                        t.live()
                    },
                );
            }
            {
                rt::temp!(t, NotAssignable);
                ZoneVector::<NotAssignable>::insert_ptr_ptr(
                    &raw mut v,
                    ZoneVector::<NotAssignable>::end(&raw mut v),
                    1,
                    {
                        NotAssignable::construct(t.p(), 5);
                        t.live()
                    },
                );
            }
            Self::check_consistency_not_assignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin: &[1i32, 2, 3, 4, 5] as *const [i32; 5] as *const i32, __size: 5 },
            );
        }
        // Test the "insufficient capacity" case in PrepareForInsertion.
        {
            rt::scoped!(
                ZoneVector<NotAssignable>,
                v = ZoneVector::<NotAssignable>::new(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
                ))
            );
            let _cmp = cmp_eq_impl_i32_usize(0, ZoneVector::<NotAssignable>::capacity(&raw const v));
            rt::check!(_cmp, v8_fatal, c"0 == v.capacity()");
            {
                rt::temp!(t, NotAssignable);
                ZoneVector::<NotAssignable>::insert_ptr_ptr(
                    &raw mut v,
                    ZoneVector::<NotAssignable>::begin(&raw mut v),
                    1,
                    {
                        NotAssignable::construct(t.p(), 5);
                        t.live()
                    },
                );
            }
            Self::check_consistency_not_assignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin: &[5i32] as *const [i32; 1] as *const i32, __size: 1 },
            );
            {
                let mut src = rt::room!([NotAssignable; 4]);
                NotAssignable::construct(&raw mut src as *mut NotAssignable, 1);
                NotAssignable::construct((&raw mut src as *mut NotAssignable).add(1), 2);
                NotAssignable::construct((&raw mut src as *mut NotAssignable).add(2), 3);
                NotAssignable::construct((&raw mut src as *mut NotAssignable).add(3), 4);
                let _src = rt::guard(&raw mut src);
                ZoneVector::<NotAssignable>::insert(
                    &raw mut v,
                    ZoneVector::<NotAssignable>::begin(&raw mut v),
                    &raw mut src as *mut NotAssignable,
                    end::<NotAssignable, 4>(&raw mut src),
                );
            }
            Self::check_consistency_not_assignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin: &[1i32, 2, 3, 4, 5] as *const [i32; 5] as *const i32, __size: 5 },
            );
        }
        // Test "case 1" of sufficient capacity in PrepareForInsertion.
        {
            rt::scoped!(
                ZoneVector<NotAssignable>,
                v = {
                    rt::temp!(t, [NotAssignable; 5]);
                    let a = t.p() as *mut NotAssignable;
                    NotAssignable::construct(a, 1);
                    NotAssignable::construct(a.add(1), 2);
                    NotAssignable::construct(a.add(2), 3);
                    NotAssignable::construct(a.add(3), 4);
                    NotAssignable::construct(a.add(4), 5);
                    ZoneVector::<NotAssignable>::with_list_2(
                        initializer_list::<NotAssignable> { __begin: t.live() as *const NotAssignable, __size: 5 },
                        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                        ),
                    )
                }
            );
            ZoneVector::<NotAssignable>::reserve_4(&raw mut v, 10);
            let _cmp = cmp_eq_impl_i32_usize(10, ZoneVector::<NotAssignable>::capacity(&raw const v));
            rt::check!(_cmp, v8_fatal, c"10 == v.capacity()");
            Self::check_consistency_not_assignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin: &[1i32, 2, 3, 4, 5] as *const [i32; 5] as *const i32, __size: 5 },
            );
            {
                let mut src = rt::room!([NotAssignable; 4]);
                NotAssignable::construct(&raw mut src as *mut NotAssignable, 11);
                NotAssignable::construct((&raw mut src as *mut NotAssignable).add(1), 12);
                NotAssignable::construct((&raw mut src as *mut NotAssignable).add(2), 13);
                NotAssignable::construct((&raw mut src as *mut NotAssignable).add(3), 14);
                let _src = rt::guard(&raw mut src);
                ZoneVector::<NotAssignable>::insert(
                    &raw mut v,
                    ZoneVector::<NotAssignable>::at(&raw mut v, 3),
                    &raw mut src as *mut NotAssignable,
                    end::<NotAssignable, 4>(&raw mut src),
                );
            }
            Self::check_consistency_not_assignable(
                this,
                &raw mut v,
                initializer_list::<i32> {
                    __begin: &[1i32, 2, 3, 11, 12, 13, 14, 4, 5] as *const [i32; 9] as *const i32,
                    __size: 9,
                },
            );
        }
        // Test "case 2" of sufficient capacity in PrepareForInsertion.
        {
            rt::scoped!(
                ZoneVector<NotAssignable>,
                v = {
                    rt::temp!(t, [NotAssignable; 5]);
                    let a = t.p() as *mut NotAssignable;
                    NotAssignable::construct(a, 1);
                    NotAssignable::construct(a.add(1), 2);
                    NotAssignable::construct(a.add(2), 3);
                    NotAssignable::construct(a.add(3), 4);
                    NotAssignable::construct(a.add(4), 5);
                    ZoneVector::<NotAssignable>::with_list_2(
                        initializer_list::<NotAssignable> { __begin: t.live() as *const NotAssignable, __size: 5 },
                        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                        ),
                    )
                }
            );
            ZoneVector::<NotAssignable>::reserve_4(&raw mut v, 10);
            {
                let mut src = rt::room!([NotAssignable; 2]);
                NotAssignable::construct(&raw mut src as *mut NotAssignable, 11);
                NotAssignable::construct((&raw mut src as *mut NotAssignable).add(1), 12);
                let _src = rt::guard(&raw mut src);
                ZoneVector::<NotAssignable>::insert(
                    &raw mut v,
                    ZoneVector::<NotAssignable>::at(&raw mut v, 2),
                    &raw mut src as *mut NotAssignable,
                    end::<NotAssignable, 2>(&raw mut src),
                );
            }
            Self::check_consistency_not_assignable(
                this,
                &raw mut v,
                initializer_list::<i32> {
                    __begin: &[1i32, 2, 11, 12, 3, 4, 5] as *const [i32; 7] as *const i32,
                    __size: 7,
                },
            );
        }
        LiveSet::<NotAssignable>::check_empty(live_set_not_assignable());
        // For good measure, test the edge case where we're inserting exactly
        // as many elements as we're moving.
        {
            rt::scoped!(
                ZoneVector<NotAssignable>,
                v = {
                    rt::temp!(t, [NotAssignable; 4]);
                    let a = t.p() as *mut NotAssignable;
                    NotAssignable::construct(a, 1);
                    NotAssignable::construct(a.add(1), 2);
                    NotAssignable::construct(a.add(2), 3);
                    NotAssignable::construct(a.add(3), 4);
                    ZoneVector::<NotAssignable>::with_list_2(
                        initializer_list::<NotAssignable> { __begin: t.live() as *const NotAssignable, __size: 4 },
                        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                        ),
                    )
                }
            );
            ZoneVector::<NotAssignable>::reserve_4(&raw mut v, 10);
            {
                let mut src = rt::room!([NotAssignable; 2]);
                NotAssignable::construct(&raw mut src as *mut NotAssignable, 11);
                NotAssignable::construct((&raw mut src as *mut NotAssignable).add(1), 12);
                let _src = rt::guard(&raw mut src);
                ZoneVector::<NotAssignable>::insert(
                    &raw mut v,
                    ZoneVector::<NotAssignable>::at(&raw mut v, 2),
                    &raw mut src as *mut NotAssignable,
                    end::<NotAssignable, 2>(&raw mut src),
                );
            }
        }
    }

    #[inline]
    pub unsafe fn insert_trivial(this: *mut Self) {
        // Check that we can insert (by iterator) in the right positions.
        let mut v = ZoneVector::<Trivial>::with_list(
            initializer_list::<Trivial> {
                __begin: &[Trivial::new(2), Trivial::new(4)] as *const [Trivial; 2] as *const Trivial,
                __size: 2,
            },
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
        );
        {
            let mut src1: [Trivial; 1] = [Trivial::new(1)];
            let mut src3: [Trivial; 1] = [Trivial::new(3)];
            let mut src5: [Trivial; 1] = [Trivial::new(5)];
            ZoneVector::<Trivial>::insert_ptr_2(
                &raw mut v,
                ZoneVector::<Trivial>::at(&raw mut v, 0),
                &raw mut src1 as *mut Trivial,
                end::<Trivial, 1>(&raw mut src1),
            );
            ZoneVector::<Trivial>::insert_ptr_2(
                &raw mut v,
                ZoneVector::<Trivial>::at(&raw mut v, 2),
                &raw mut src3 as *mut Trivial,
                end::<Trivial, 1>(&raw mut src3),
            );
            ZoneVector::<Trivial>::insert_ptr_2(
                &raw mut v,
                ZoneVector::<Trivial>::end(&raw mut v),
                &raw mut src5 as *mut Trivial,
                end::<Trivial, 1>(&raw mut src5),
            );
        }
        Self::check_consistency_trivial(
            this,
            &raw mut v,
            initializer_list::<i32> { __begin: &[1i32, 2, 3, 4, 5] as *const [i32; 5] as *const i32, __size: 5 },
        );
        // Check that we can insert (by count) in the right positions.
        let mut v = ZoneVector::<Trivial>::with_list(
            initializer_list::<Trivial> {
                __begin: &[Trivial::new(2), Trivial::new(4)] as *const [Trivial; 2] as *const Trivial,
                __size: 2,
            },
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
        );
        ZoneVector::<Trivial>::insert_ptr_3(&raw mut v, ZoneVector::<Trivial>::at(&raw mut v, 0), 1, &Trivial::new(1));
        ZoneVector::<Trivial>::insert_ptr_3(&raw mut v, ZoneVector::<Trivial>::at(&raw mut v, 2), 1, &Trivial::new(3));
        ZoneVector::<Trivial>::insert_ptr_3(&raw mut v, ZoneVector::<Trivial>::end(&raw mut v), 1, &Trivial::new(5));
        Self::check_consistency_trivial(
            this,
            &raw mut v,
            initializer_list::<i32> { __begin: &[1i32, 2, 3, 4, 5] as *const [i32; 5] as *const i32, __size: 5 },
        );
        // Test the "insufficient capacity" case in PrepareForInsertion.
        let mut v = ZoneVector::<Trivial>::new(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        ));
        let _cmp = cmp_eq_impl_i32_usize(0, ZoneVector::<Trivial>::capacity(&raw const v));
        rt::check!(_cmp, v8_fatal, c"0 == v.capacity()");
        ZoneVector::<Trivial>::insert_ptr_3(&raw mut v, ZoneVector::<Trivial>::begin(&raw mut v), 1, &Trivial::new(5));
        Self::check_consistency_trivial(
            this,
            &raw mut v,
            initializer_list::<i32> { __begin: &[5i32] as *const [i32; 1] as *const i32, __size: 1 },
        );
        {
            let mut src: [Trivial; 4] = [Trivial::new(1), Trivial::new(2), Trivial::new(3), Trivial::new(4)];
            ZoneVector::<Trivial>::insert_ptr_2(
                &raw mut v,
                ZoneVector::<Trivial>::begin(&raw mut v),
                &raw mut src as *mut Trivial,
                end::<Trivial, 4>(&raw mut src),
            );
        }
        Self::check_consistency_trivial(
            this,
            &raw mut v,
            initializer_list::<i32> { __begin: &[1i32, 2, 3, 4, 5] as *const [i32; 5] as *const i32, __size: 5 },
        );
        // Test "case 1" of sufficient capacity in PrepareForInsertion.
        let mut v = ZoneVector::<Trivial>::with_list(
            initializer_list::<Trivial> {
                __begin: &[Trivial::new(1), Trivial::new(2), Trivial::new(3), Trivial::new(4), Trivial::new(5)]
                    as *const [Trivial; 5] as *const Trivial,
                __size: 5,
            },
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
        );
        ZoneVector::<Trivial>::reserve(&raw mut v, 10);
        let _cmp = cmp_eq_impl_i32_usize(10, ZoneVector::<Trivial>::capacity(&raw const v));
        rt::check!(_cmp, v8_fatal, c"10 == v.capacity()");
        Self::check_consistency_trivial(
            this,
            &raw mut v,
            initializer_list::<i32> { __begin: &[1i32, 2, 3, 4, 5] as *const [i32; 5] as *const i32, __size: 5 },
        );
        {
            let mut src: [Trivial; 4] = [Trivial::new(11), Trivial::new(12), Trivial::new(13), Trivial::new(14)];
            ZoneVector::<Trivial>::insert_ptr_2(
                &raw mut v,
                ZoneVector::<Trivial>::at(&raw mut v, 3),
                &raw mut src as *mut Trivial,
                end::<Trivial, 4>(&raw mut src),
            );
        }
        Self::check_consistency_trivial(
            this,
            &raw mut v,
            initializer_list::<i32> {
                __begin: &[1i32, 2, 3, 11, 12, 13, 14, 4, 5] as *const [i32; 9] as *const i32,
                __size: 9,
            },
        );
        // Test "case 2" of sufficient capacity in PrepareForInsertion.
        let mut v = ZoneVector::<Trivial>::with_list(
            initializer_list::<Trivial> {
                __begin: &[Trivial::new(1), Trivial::new(2), Trivial::new(3), Trivial::new(4), Trivial::new(5)]
                    as *const [Trivial; 5] as *const Trivial,
                __size: 5,
            },
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
        );
        ZoneVector::<Trivial>::reserve(&raw mut v, 10);
        {
            let mut src: [Trivial; 2] = [Trivial::new(11), Trivial::new(12)];
            ZoneVector::<Trivial>::insert_ptr_2(
                &raw mut v,
                ZoneVector::<Trivial>::at(&raw mut v, 2),
                &raw mut src as *mut Trivial,
                end::<Trivial, 2>(&raw mut src),
            );
        }
        Self::check_consistency_trivial(
            this,
            &raw mut v,
            initializer_list::<i32> {
                __begin: &[1i32, 2, 11, 12, 3, 4, 5] as *const [i32; 7] as *const i32,
                __size: 7,
            },
        );
        LiveSetTrivial::check_empty(live_set_trivial());
        // For good measure, test the edge case where we're inserting exactly
        // as many elements as we're moving.
        let mut v = ZoneVector::<Trivial>::with_list(
            initializer_list::<Trivial> {
                __begin: &[Trivial::new(1), Trivial::new(2), Trivial::new(3), Trivial::new(4)] as *const [Trivial; 4]
                    as *const Trivial,
                __size: 4,
            },
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
        );
        ZoneVector::<Trivial>::reserve(&raw mut v, 10);
        let mut src: [Trivial; 2] = [Trivial::new(11), Trivial::new(12)];
        ZoneVector::<Trivial>::insert_ptr_2(
            &raw mut v,
            ZoneVector::<Trivial>::at(&raw mut v, 2),
            &raw mut src as *mut Trivial,
            end::<Trivial, 2>(&raw mut src),
        );
    }

    #[inline]
    pub unsafe fn erase_copy_assignable(this: *mut Self) {
        // Erase one element.
        {
            rt::scoped!(
                ZoneVector<CopyAssignable>,
                v = {
                    rt::temp!(t, [CopyAssignable; 3]);
                    let a = t.p() as *mut CopyAssignable;
                    CopyAssignable::construct(a, 1);
                    CopyAssignable::construct(a.add(1), 2);
                    CopyAssignable::construct(a.add(2), 3);
                    ZoneVector::<CopyAssignable>::with_list_2(
                        initializer_list::<CopyAssignable> { __begin: t.live() as *const CopyAssignable, __size: 3 },
                        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                        ),
                    )
                }
            );
            ZoneVector::<CopyAssignable>::erase(&raw mut v, ZoneVector::<CopyAssignable>::at(&raw mut v, 1));
            Self::check_consistency_copy_assignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin: &[1i32, 3] as *const [i32; 2] as *const i32, __size: 2 },
            );
        }
        // Erase a range.
        {
            rt::scoped!(
                ZoneVector<CopyAssignable>,
                v = {
                    rt::temp!(t, [CopyAssignable; 4]);
                    let a = t.p() as *mut CopyAssignable;
                    CopyAssignable::construct(a, 1);
                    CopyAssignable::construct(a.add(1), 2);
                    CopyAssignable::construct(a.add(2), 3);
                    CopyAssignable::construct(a.add(3), 4);
                    ZoneVector::<CopyAssignable>::with_list_2(
                        initializer_list::<CopyAssignable> { __begin: t.live() as *const CopyAssignable, __size: 4 },
                        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                        ),
                    )
                }
            );
            ZoneVector::<CopyAssignable>::erase_with_last(
                &raw mut v,
                ZoneVector::<CopyAssignable>::at(&raw mut v, 1),
                ZoneVector::<CopyAssignable>::at(&raw mut v, 3),
            );
            Self::check_consistency_copy_assignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin: &[1i32, 4] as *const [i32; 2] as *const i32, __size: 2 },
            );
        }
        // Erase first element.
        {
            rt::scoped!(
                ZoneVector<CopyAssignable>,
                v = {
                    rt::temp!(t, [CopyAssignable; 3]);
                    let a = t.p() as *mut CopyAssignable;
                    CopyAssignable::construct(a, 1);
                    CopyAssignable::construct(a.add(1), 2);
                    CopyAssignable::construct(a.add(2), 3);
                    ZoneVector::<CopyAssignable>::with_list_2(
                        initializer_list::<CopyAssignable> { __begin: t.live() as *const CopyAssignable, __size: 3 },
                        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                        ),
                    )
                }
            );
            ZoneVector::<CopyAssignable>::erase(&raw mut v, ZoneVector::<CopyAssignable>::begin(&raw mut v));
            Self::check_consistency_copy_assignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin: &[2i32, 3] as *const [i32; 2] as *const i32, __size: 2 },
            );
        }
        // Erase last element.
        {
            rt::scoped!(
                ZoneVector<CopyAssignable>,
                v = {
                    rt::temp!(t, [CopyAssignable; 3]);
                    let a = t.p() as *mut CopyAssignable;
                    CopyAssignable::construct(a, 1);
                    CopyAssignable::construct(a.add(1), 2);
                    CopyAssignable::construct(a.add(2), 3);
                    ZoneVector::<CopyAssignable>::with_list_2(
                        initializer_list::<CopyAssignable> { __begin: t.live() as *const CopyAssignable, __size: 3 },
                        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                        ),
                    )
                }
            );
            ZoneVector::<CopyAssignable>::erase(&raw mut v, ZoneVector::<CopyAssignable>::at(&raw mut v, 2));
            Self::check_consistency_copy_assignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin: &[1i32, 2] as *const [i32; 2] as *const i32, __size: 2 },
            );
        }
        // Erase nothing (empty range).
        {
            rt::scoped!(
                ZoneVector<CopyAssignable>,
                v = {
                    rt::temp!(t, [CopyAssignable; 3]);
                    let a = t.p() as *mut CopyAssignable;
                    CopyAssignable::construct(a, 1);
                    CopyAssignable::construct(a.add(1), 2);
                    CopyAssignable::construct(a.add(2), 3);
                    ZoneVector::<CopyAssignable>::with_list_2(
                        initializer_list::<CopyAssignable> { __begin: t.live() as *const CopyAssignable, __size: 3 },
                        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                        ),
                    )
                }
            );
            ZoneVector::<CopyAssignable>::erase_with_last(
                &raw mut v,
                ZoneVector::<CopyAssignable>::begin(&raw mut v),
                ZoneVector::<CopyAssignable>::begin(&raw mut v),
            );
            Self::check_consistency_copy_assignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size: 3 },
            );
            ZoneVector::<CopyAssignable>::erase_with_last(
                &raw mut v,
                ZoneVector::<CopyAssignable>::at(&raw mut v, 1),
                ZoneVector::<CopyAssignable>::at(&raw mut v, 1),
            );
            Self::check_consistency_copy_assignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size: 3 },
            );
            ZoneVector::<CopyAssignable>::erase_with_last(
                &raw mut v,
                ZoneVector::<CopyAssignable>::end(&raw mut v),
                ZoneVector::<CopyAssignable>::end(&raw mut v),
            );
            Self::check_consistency_copy_assignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size: 3 },
            );
        }
        LiveSet::<CopyAssignable>::check_empty(live_set_copy_assignable());
    }

    #[inline]
    pub unsafe fn erase_move_assignable(this: *mut Self) {
        // Erase one element.
        {
            rt::scoped!(
                ZoneVector<MoveAssignable>,
                v = {
                    rt::temp!(t, [MoveAssignable; 3]);
                    let a = t.p() as *mut MoveAssignable;
                    MoveAssignable::construct(a, 1);
                    MoveAssignable::construct(a.add(1), 2);
                    MoveAssignable::construct(a.add(2), 3);
                    ZoneVector::<MoveAssignable>::with_list_2(
                        initializer_list::<MoveAssignable> { __begin: t.live() as *const MoveAssignable, __size: 3 },
                        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                        ),
                    )
                }
            );
            ZoneVector::<MoveAssignable>::erase(&raw mut v, ZoneVector::<MoveAssignable>::at(&raw mut v, 1));
            Self::check_consistency_move_assignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin: &[1i32, 3] as *const [i32; 2] as *const i32, __size: 2 },
            );
        }
        // Erase a range.
        {
            rt::scoped!(
                ZoneVector<MoveAssignable>,
                v = {
                    rt::temp!(t, [MoveAssignable; 4]);
                    let a = t.p() as *mut MoveAssignable;
                    MoveAssignable::construct(a, 1);
                    MoveAssignable::construct(a.add(1), 2);
                    MoveAssignable::construct(a.add(2), 3);
                    MoveAssignable::construct(a.add(3), 4);
                    ZoneVector::<MoveAssignable>::with_list_2(
                        initializer_list::<MoveAssignable> { __begin: t.live() as *const MoveAssignable, __size: 4 },
                        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                        ),
                    )
                }
            );
            ZoneVector::<MoveAssignable>::erase_with_last(
                &raw mut v,
                ZoneVector::<MoveAssignable>::at(&raw mut v, 1),
                ZoneVector::<MoveAssignable>::at(&raw mut v, 3),
            );
            Self::check_consistency_move_assignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin: &[1i32, 4] as *const [i32; 2] as *const i32, __size: 2 },
            );
        }
        // Erase first element.
        {
            rt::scoped!(
                ZoneVector<MoveAssignable>,
                v = {
                    rt::temp!(t, [MoveAssignable; 3]);
                    let a = t.p() as *mut MoveAssignable;
                    MoveAssignable::construct(a, 1);
                    MoveAssignable::construct(a.add(1), 2);
                    MoveAssignable::construct(a.add(2), 3);
                    ZoneVector::<MoveAssignable>::with_list_2(
                        initializer_list::<MoveAssignable> { __begin: t.live() as *const MoveAssignable, __size: 3 },
                        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                        ),
                    )
                }
            );
            ZoneVector::<MoveAssignable>::erase(&raw mut v, ZoneVector::<MoveAssignable>::begin(&raw mut v));
            Self::check_consistency_move_assignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin: &[2i32, 3] as *const [i32; 2] as *const i32, __size: 2 },
            );
        }
        // Erase last element.
        {
            rt::scoped!(
                ZoneVector<MoveAssignable>,
                v = {
                    rt::temp!(t, [MoveAssignable; 3]);
                    let a = t.p() as *mut MoveAssignable;
                    MoveAssignable::construct(a, 1);
                    MoveAssignable::construct(a.add(1), 2);
                    MoveAssignable::construct(a.add(2), 3);
                    ZoneVector::<MoveAssignable>::with_list_2(
                        initializer_list::<MoveAssignable> { __begin: t.live() as *const MoveAssignable, __size: 3 },
                        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                        ),
                    )
                }
            );
            ZoneVector::<MoveAssignable>::erase(&raw mut v, ZoneVector::<MoveAssignable>::at(&raw mut v, 2));
            Self::check_consistency_move_assignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin: &[1i32, 2] as *const [i32; 2] as *const i32, __size: 2 },
            );
        }
        // Erase nothing (empty range).
        {
            rt::scoped!(
                ZoneVector<MoveAssignable>,
                v = {
                    rt::temp!(t, [MoveAssignable; 3]);
                    let a = t.p() as *mut MoveAssignable;
                    MoveAssignable::construct(a, 1);
                    MoveAssignable::construct(a.add(1), 2);
                    MoveAssignable::construct(a.add(2), 3);
                    ZoneVector::<MoveAssignable>::with_list_2(
                        initializer_list::<MoveAssignable> { __begin: t.live() as *const MoveAssignable, __size: 3 },
                        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                        ),
                    )
                }
            );
            ZoneVector::<MoveAssignable>::erase_with_last(
                &raw mut v,
                ZoneVector::<MoveAssignable>::begin(&raw mut v),
                ZoneVector::<MoveAssignable>::begin(&raw mut v),
            );
            Self::check_consistency_move_assignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size: 3 },
            );
            ZoneVector::<MoveAssignable>::erase_with_last(
                &raw mut v,
                ZoneVector::<MoveAssignable>::at(&raw mut v, 1),
                ZoneVector::<MoveAssignable>::at(&raw mut v, 1),
            );
            Self::check_consistency_move_assignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size: 3 },
            );
            ZoneVector::<MoveAssignable>::erase_with_last(
                &raw mut v,
                ZoneVector::<MoveAssignable>::end(&raw mut v),
                ZoneVector::<MoveAssignable>::end(&raw mut v),
            );
            Self::check_consistency_move_assignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size: 3 },
            );
        }
        LiveSet::<MoveAssignable>::check_empty(live_set_move_assignable());
    }

    #[inline]
    pub unsafe fn erase_not_assignable(this: *mut Self) {
        // Erase one element.
        {
            rt::scoped!(
                ZoneVector<NotAssignable>,
                v = {
                    rt::temp!(t, [NotAssignable; 3]);
                    let a = t.p() as *mut NotAssignable;
                    NotAssignable::construct(a, 1);
                    NotAssignable::construct(a.add(1), 2);
                    NotAssignable::construct(a.add(2), 3);
                    ZoneVector::<NotAssignable>::with_list_2(
                        initializer_list::<NotAssignable> { __begin: t.live() as *const NotAssignable, __size: 3 },
                        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                        ),
                    )
                }
            );
            ZoneVector::<NotAssignable>::erase(&raw mut v, ZoneVector::<NotAssignable>::at(&raw mut v, 1));
            Self::check_consistency_not_assignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin: &[1i32, 3] as *const [i32; 2] as *const i32, __size: 2 },
            );
        }
        // Erase a range.
        {
            rt::scoped!(
                ZoneVector<NotAssignable>,
                v = {
                    rt::temp!(t, [NotAssignable; 4]);
                    let a = t.p() as *mut NotAssignable;
                    NotAssignable::construct(a, 1);
                    NotAssignable::construct(a.add(1), 2);
                    NotAssignable::construct(a.add(2), 3);
                    NotAssignable::construct(a.add(3), 4);
                    ZoneVector::<NotAssignable>::with_list_2(
                        initializer_list::<NotAssignable> { __begin: t.live() as *const NotAssignable, __size: 4 },
                        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                        ),
                    )
                }
            );
            ZoneVector::<NotAssignable>::erase_with_last(
                &raw mut v,
                ZoneVector::<NotAssignable>::at(&raw mut v, 1),
                ZoneVector::<NotAssignable>::at(&raw mut v, 3),
            );
            Self::check_consistency_not_assignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin: &[1i32, 4] as *const [i32; 2] as *const i32, __size: 2 },
            );
        }
        // Erase first element.
        {
            rt::scoped!(
                ZoneVector<NotAssignable>,
                v = {
                    rt::temp!(t, [NotAssignable; 3]);
                    let a = t.p() as *mut NotAssignable;
                    NotAssignable::construct(a, 1);
                    NotAssignable::construct(a.add(1), 2);
                    NotAssignable::construct(a.add(2), 3);
                    ZoneVector::<NotAssignable>::with_list_2(
                        initializer_list::<NotAssignable> { __begin: t.live() as *const NotAssignable, __size: 3 },
                        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                        ),
                    )
                }
            );
            ZoneVector::<NotAssignable>::erase(&raw mut v, ZoneVector::<NotAssignable>::begin(&raw mut v));
            Self::check_consistency_not_assignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin: &[2i32, 3] as *const [i32; 2] as *const i32, __size: 2 },
            );
        }
        // Erase last element.
        {
            rt::scoped!(
                ZoneVector<NotAssignable>,
                v = {
                    rt::temp!(t, [NotAssignable; 3]);
                    let a = t.p() as *mut NotAssignable;
                    NotAssignable::construct(a, 1);
                    NotAssignable::construct(a.add(1), 2);
                    NotAssignable::construct(a.add(2), 3);
                    ZoneVector::<NotAssignable>::with_list_2(
                        initializer_list::<NotAssignable> { __begin: t.live() as *const NotAssignable, __size: 3 },
                        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                        ),
                    )
                }
            );
            ZoneVector::<NotAssignable>::erase(&raw mut v, ZoneVector::<NotAssignable>::at(&raw mut v, 2));
            Self::check_consistency_not_assignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin: &[1i32, 2] as *const [i32; 2] as *const i32, __size: 2 },
            );
        }
        // Erase nothing (empty range).
        {
            rt::scoped!(
                ZoneVector<NotAssignable>,
                v = {
                    rt::temp!(t, [NotAssignable; 3]);
                    let a = t.p() as *mut NotAssignable;
                    NotAssignable::construct(a, 1);
                    NotAssignable::construct(a.add(1), 2);
                    NotAssignable::construct(a.add(2), 3);
                    ZoneVector::<NotAssignable>::with_list_2(
                        initializer_list::<NotAssignable> { __begin: t.live() as *const NotAssignable, __size: 3 },
                        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                        ),
                    )
                }
            );
            ZoneVector::<NotAssignable>::erase_with_last(
                &raw mut v,
                ZoneVector::<NotAssignable>::begin(&raw mut v),
                ZoneVector::<NotAssignable>::begin(&raw mut v),
            );
            Self::check_consistency_not_assignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size: 3 },
            );
            ZoneVector::<NotAssignable>::erase_with_last(
                &raw mut v,
                ZoneVector::<NotAssignable>::at(&raw mut v, 1),
                ZoneVector::<NotAssignable>::at(&raw mut v, 1),
            );
            Self::check_consistency_not_assignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size: 3 },
            );
            ZoneVector::<NotAssignable>::erase_with_last(
                &raw mut v,
                ZoneVector::<NotAssignable>::end(&raw mut v),
                ZoneVector::<NotAssignable>::end(&raw mut v),
            );
            Self::check_consistency_not_assignable(
                this,
                &raw mut v,
                initializer_list::<i32> { __begin: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size: 3 },
            );
        }
        LiveSet::<NotAssignable>::check_empty(live_set_not_assignable());
    }

    #[inline]
    pub unsafe fn erase_trivial(this: *mut Self) {
        // Erase one element.
        let mut v = ZoneVector::<Trivial>::with_list(
            initializer_list::<Trivial> {
                __begin: &[Trivial::new(1), Trivial::new(2), Trivial::new(3)] as *const [Trivial; 3] as *const Trivial,
                __size: 3,
            },
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
        );
        ZoneVector::<Trivial>::erase(&raw mut v, ZoneVector::<Trivial>::at(&raw mut v, 1));
        Self::check_consistency_trivial(
            this,
            &raw mut v,
            initializer_list::<i32> { __begin: &[1i32, 3] as *const [i32; 2] as *const i32, __size: 2 },
        );
        // Erase a range.
        let mut v = ZoneVector::<Trivial>::with_list(
            initializer_list::<Trivial> {
                __begin: &[Trivial::new(1), Trivial::new(2), Trivial::new(3), Trivial::new(4)] as *const [Trivial; 4]
                    as *const Trivial,
                __size: 4,
            },
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
        );
        ZoneVector::<Trivial>::erase_with_last(
            &raw mut v,
            ZoneVector::<Trivial>::at(&raw mut v, 1),
            ZoneVector::<Trivial>::at(&raw mut v, 3),
        );
        Self::check_consistency_trivial(
            this,
            &raw mut v,
            initializer_list::<i32> { __begin: &[1i32, 4] as *const [i32; 2] as *const i32, __size: 2 },
        );
        // Erase first element.
        let mut v = ZoneVector::<Trivial>::with_list(
            initializer_list::<Trivial> {
                __begin: &[Trivial::new(1), Trivial::new(2), Trivial::new(3)] as *const [Trivial; 3] as *const Trivial,
                __size: 3,
            },
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
        );
        ZoneVector::<Trivial>::erase(&raw mut v, ZoneVector::<Trivial>::begin(&raw mut v));
        Self::check_consistency_trivial(
            this,
            &raw mut v,
            initializer_list::<i32> { __begin: &[2i32, 3] as *const [i32; 2] as *const i32, __size: 2 },
        );
        // Erase last element.
        let mut v = ZoneVector::<Trivial>::with_list(
            initializer_list::<Trivial> {
                __begin: &[Trivial::new(1), Trivial::new(2), Trivial::new(3)] as *const [Trivial; 3] as *const Trivial,
                __size: 3,
            },
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
        );
        ZoneVector::<Trivial>::erase(&raw mut v, ZoneVector::<Trivial>::at(&raw mut v, 2));
        Self::check_consistency_trivial(
            this,
            &raw mut v,
            initializer_list::<i32> { __begin: &[1i32, 2] as *const [i32; 2] as *const i32, __size: 2 },
        );
        // Erase nothing (empty range).
        let mut v = ZoneVector::<Trivial>::with_list(
            initializer_list::<Trivial> {
                __begin: &[Trivial::new(1), Trivial::new(2), Trivial::new(3)] as *const [Trivial; 3] as *const Trivial,
                __size: 3,
            },
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
        );
        ZoneVector::<Trivial>::erase_with_last(
            &raw mut v,
            ZoneVector::<Trivial>::begin(&raw mut v),
            ZoneVector::<Trivial>::begin(&raw mut v),
        );
        Self::check_consistency_trivial(
            this,
            &raw mut v,
            initializer_list::<i32> { __begin: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size: 3 },
        );
        ZoneVector::<Trivial>::erase_with_last(
            &raw mut v,
            ZoneVector::<Trivial>::at(&raw mut v, 1),
            ZoneVector::<Trivial>::at(&raw mut v, 1),
        );
        Self::check_consistency_trivial(
            this,
            &raw mut v,
            initializer_list::<i32> { __begin: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size: 3 },
        );
        ZoneVector::<Trivial>::erase_with_last(
            &raw mut v,
            ZoneVector::<Trivial>::end(&raw mut v),
            ZoneVector::<Trivial>::end(&raw mut v),
        );
        Self::check_consistency_trivial(
            this,
            &raw mut v,
            initializer_list::<i32> { __begin: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size: 3 },
        );
        LiveSetTrivial::check_empty(live_set_trivial());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneVectorTestVtable {
    pub destroy: unsafe fn(*mut ZoneVectorTest),
    pub delete: unsafe fn(*mut ZoneVectorTest),
    pub set_up: unsafe fn(*mut ZoneVectorTest),
    pub tear_down: unsafe fn(*mut ZoneVectorTest),
    pub test_body: unsafe fn(*mut ZoneVectorTest),
    pub setup: unsafe fn(*mut ZoneVectorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ZONE_VECTOR_TEST_VTABLE: rt::Const<(rt::VTable<ZoneVectorTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ZoneVectorTestVtable {
        destroy: ZoneVectorTest::destroy,
        delete: |p0| unsafe {
            ZoneVectorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneVectorTestBasicTest {
    pub base: ZoneVectorTest,
}

impl ZoneVectorTestBasicTest {
    pub unsafe fn test_body(this: *mut Self) {
        ZoneVectorTest::basic_trivial(this as *mut ZoneVectorTest);
        ZoneVectorTest::basic_copy_assignable(this as *mut ZoneVectorTest);
        ZoneVectorTest::basic_move_assignable(this as *mut ZoneVectorTest);
        ZoneVectorTest::basic_not_assignable(this as *mut ZoneVectorTest);
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrZoneVectorTestBasicTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ZoneVectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Basic".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_zone_vector_test(),
            SuiteApiResolver::<ZoneVectorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/zone/zone-vector-unittest.cc".as_ptr(),
                345,
            ),
            SuiteApiResolver::<ZoneVectorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/zone/zone-vector-unittest.cc".as_ptr(),
                345,
            ),
            UniquePtrZoneVectorTestBasicTest::release({
                *t_4.p() =
                    make_unique::<TestFactoryImplVtable<ZoneVectorTestBasicTest>>(TestFactoryImplVtable::<
                        ZoneVectorTestBasicTest,
                    >::new_zone_vector_test_basic_test(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ZoneVectorTestBasicTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ZoneVectorTest::construct(this as *mut ZoneVectorTest);
        *(this as *mut *const rt::Table) = &raw const ZONE_VECTOR_TEST_BASIC_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ZoneVectorTest::destroy(this as *mut ZoneVectorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneVectorTestBasicTestVtable {
    pub destroy: unsafe fn(*mut ZoneVectorTestBasicTest),
    pub delete: unsafe fn(*mut ZoneVectorTestBasicTest),
    pub set_up: unsafe fn(*mut ZoneVectorTestBasicTest),
    pub tear_down: unsafe fn(*mut ZoneVectorTestBasicTest),
    pub test_body: unsafe fn(*mut ZoneVectorTestBasicTest),
    pub setup: unsafe fn(*mut ZoneVectorTestBasicTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ZONE_VECTOR_TEST_BASIC_TEST_VTABLE: rt::Const<(rt::VTable<ZoneVectorTestBasicTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ZoneVectorTestBasicTestVtable {
            destroy: ZoneVectorTestBasicTest::destroy,
            delete: |p0| unsafe {
                ZoneVectorTestBasicTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: ZoneVectorTestBasicTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneVectorTestAssignTest {
    pub base: ZoneVectorTest,
}

impl ZoneVectorTestAssignTest {
    pub unsafe fn test_body(this: *mut Self) {
        ZoneVectorTest::assign_trivial(this as *mut ZoneVectorTest);
        ZoneVectorTest::assign_copy_assignable(this as *mut ZoneVectorTest);
        ZoneVectorTest::assign_move_assignable(this as *mut ZoneVectorTest);
        ZoneVectorTest::assign_not_assignable(this as *mut ZoneVectorTest);
    }
}

pub static ZONE_VECTOR_TEST_ASSIGN_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_zone_vector_test_assign_test_test_info() {
    *ZONE_VECTOR_TEST_ASSIGN_TEST_TEST_INFO.start() =
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, UniquePtrZoneVectorTestAssignTest);
            <basic_string<i8>>::construct_with_s(t.p(), c"ZoneVectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
            make_and_register_test_info(
                t.live(),
                c"Assign".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::construct(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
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
                get_type_id_zone_vector_test(),
                SuiteApiResolver::<ZoneVectorTest>::get_set_up_case_or_suite(
                    c"../../test/unittests/zone/zone-vector-unittest.cc".as_ptr(),
                    352,
                ),
                SuiteApiResolver::<ZoneVectorTest>::get_tear_down_case_or_suite(
                    c"../../test/unittests/zone/zone-vector-unittest.cc".as_ptr(),
                    352,
                ),
                UniquePtrZoneVectorTestAssignTest::release({
                    *t_4.p() = make_unique::<TestFactoryImplVtable<ZoneVectorTestAssignTest>>(
                        TestFactoryImplVtable::<ZoneVectorTestAssignTest>::new_zone_vector_test_assign_test(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl ZoneVectorTestAssignTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ZoneVectorTest::construct(this as *mut ZoneVectorTest);
        *(this as *mut *const rt::Table) = &raw const ZONE_VECTOR_TEST_ASSIGN_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ZoneVectorTest::destroy(this as *mut ZoneVectorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneVectorTestAssignTestVtable {
    pub destroy: unsafe fn(*mut ZoneVectorTestAssignTest),
    pub delete: unsafe fn(*mut ZoneVectorTestAssignTest),
    pub set_up: unsafe fn(*mut ZoneVectorTestAssignTest),
    pub tear_down: unsafe fn(*mut ZoneVectorTestAssignTest),
    pub test_body: unsafe fn(*mut ZoneVectorTestAssignTest),
    pub setup: unsafe fn(*mut ZoneVectorTestAssignTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ZONE_VECTOR_TEST_ASSIGN_TEST_VTABLE: rt::Const<(rt::VTable<ZoneVectorTestAssignTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ZoneVectorTestAssignTestVtable {
            destroy: ZoneVectorTestAssignTest::destroy,
            delete: |p0| unsafe {
                ZoneVectorTestAssignTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: ZoneVectorTestAssignTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneVectorTestInsertTest {
    pub base: ZoneVectorTest,
}

impl ZoneVectorTestInsertTest {
    pub unsafe fn test_body(this: *mut Self) {
        ZoneVectorTest::insert_trivial(this as *mut ZoneVectorTest);
        ZoneVectorTest::insert_copy_assignable(this as *mut ZoneVectorTest);
        ZoneVectorTest::insert_move_assignable(this as *mut ZoneVectorTest);
        ZoneVectorTest::insert_not_assignable(this as *mut ZoneVectorTest);
    }
}

pub static ZONE_VECTOR_TEST_INSERT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_zone_vector_test_insert_test_test_info() {
    *ZONE_VECTOR_TEST_INSERT_TEST_TEST_INFO.start() =
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, UniquePtrZoneVectorTestInsertTest);
            <basic_string<i8>>::construct_with_s(t.p(), c"ZoneVectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
            make_and_register_test_info(
                t.live(),
                c"Insert".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::construct(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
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
                get_type_id_zone_vector_test(),
                SuiteApiResolver::<ZoneVectorTest>::get_set_up_case_or_suite(
                    c"../../test/unittests/zone/zone-vector-unittest.cc".as_ptr(),
                    359,
                ),
                SuiteApiResolver::<ZoneVectorTest>::get_tear_down_case_or_suite(
                    c"../../test/unittests/zone/zone-vector-unittest.cc".as_ptr(),
                    359,
                ),
                UniquePtrZoneVectorTestInsertTest::release({
                    *t_4.p() = make_unique::<TestFactoryImplVtable<ZoneVectorTestInsertTest>>(
                        TestFactoryImplVtable::<ZoneVectorTestInsertTest>::new_zone_vector_test_insert_test(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl ZoneVectorTestInsertTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ZoneVectorTest::construct(this as *mut ZoneVectorTest);
        *(this as *mut *const rt::Table) = &raw const ZONE_VECTOR_TEST_INSERT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ZoneVectorTest::destroy(this as *mut ZoneVectorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneVectorTestInsertTestVtable {
    pub destroy: unsafe fn(*mut ZoneVectorTestInsertTest),
    pub delete: unsafe fn(*mut ZoneVectorTestInsertTest),
    pub set_up: unsafe fn(*mut ZoneVectorTestInsertTest),
    pub tear_down: unsafe fn(*mut ZoneVectorTestInsertTest),
    pub test_body: unsafe fn(*mut ZoneVectorTestInsertTest),
    pub setup: unsafe fn(*mut ZoneVectorTestInsertTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ZONE_VECTOR_TEST_INSERT_TEST_VTABLE: rt::Const<(rt::VTable<ZoneVectorTestInsertTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ZoneVectorTestInsertTestVtable {
            destroy: ZoneVectorTestInsertTest::destroy,
            delete: |p0| unsafe {
                ZoneVectorTestInsertTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: ZoneVectorTestInsertTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneVectorTestEraseTest {
    pub base: ZoneVectorTest,
}

impl ZoneVectorTestEraseTest {
    pub unsafe fn test_body(this: *mut Self) {
        ZoneVectorTest::erase_trivial(this as *mut ZoneVectorTest);
        ZoneVectorTest::erase_copy_assignable(this as *mut ZoneVectorTest);
        ZoneVectorTest::erase_move_assignable(this as *mut ZoneVectorTest);
        ZoneVectorTest::erase_not_assignable(this as *mut ZoneVectorTest);
    }
}

pub static ZONE_VECTOR_TEST_ERASE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_zone_vector_test_erase_test_test_info() {
    *ZONE_VECTOR_TEST_ERASE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrZoneVectorTestEraseTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ZoneVectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Erase".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_zone_vector_test(),
            SuiteApiResolver::<ZoneVectorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/zone/zone-vector-unittest.cc".as_ptr(),
                366,
            ),
            SuiteApiResolver::<ZoneVectorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/zone/zone-vector-unittest.cc".as_ptr(),
                366,
            ),
            UniquePtrZoneVectorTestEraseTest::release({
                *t_4.p() =
                    make_unique::<TestFactoryImplVtable<ZoneVectorTestEraseTest>>(TestFactoryImplVtable::<
                        ZoneVectorTestEraseTest,
                    >::new_zone_vector_test_erase_test(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ZoneVectorTestEraseTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ZoneVectorTest::construct(this as *mut ZoneVectorTest);
        *(this as *mut *const rt::Table) = &raw const ZONE_VECTOR_TEST_ERASE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ZoneVectorTest::destroy(this as *mut ZoneVectorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneVectorTestEraseTestVtable {
    pub destroy: unsafe fn(*mut ZoneVectorTestEraseTest),
    pub delete: unsafe fn(*mut ZoneVectorTestEraseTest),
    pub set_up: unsafe fn(*mut ZoneVectorTestEraseTest),
    pub tear_down: unsafe fn(*mut ZoneVectorTestEraseTest),
    pub test_body: unsafe fn(*mut ZoneVectorTestEraseTest),
    pub setup: unsafe fn(*mut ZoneVectorTestEraseTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ZONE_VECTOR_TEST_ERASE_TEST_VTABLE: rt::Const<(rt::VTable<ZoneVectorTestEraseTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ZoneVectorTestEraseTestVtable {
            destroy: ZoneVectorTestEraseTest::destroy,
            delete: |p0| unsafe {
                ZoneVectorTestEraseTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: ZoneVectorTestEraseTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));
