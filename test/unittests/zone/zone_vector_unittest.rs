// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/zone/zone-vector-unittest.cc

use std::marker::PhantomData;
use std::ptr;
use crate::lib::functional::less;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::end;
use crate::lib::memory::{
    ConstructAtChunkSourceChunk, UniquePtrZoneVectorTestAssignTest, UniquePtrZoneVectorTestBasicTest,
    UniquePtrZoneVectorTestEraseTest, UniquePtrZoneVectorTestInsertTest, allocator, make_unique, unique_ptr_2,
};
use crate::lib::optional::{
    OptionalMoveBaseCopyAssignable, OptionalMoveBaseMoveAssignable, OptionalMoveBaseNotAssignable,
    OptionalMoveBaseTrivial, __optional_destruct_base, optional,
};
use crate::lib::set::set;
use crate::lib::string::string;
use crate::lib::tree::{FindEqual, __tree, __tree_node, __tree_node_destructor, ne_tree_const_iterator};
use crate::src::base::logging::{check, check_eq, check_eq_2, v8_fatal};
use crate::src::zone::zone_containers::ZoneVector;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_zone_vector_test;
use crate::test_::unittests::test_utils::TestWithZone;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveSet<T> {
    pub set: set<Ptr<T>, less<Ptr<T>>, allocator<Ptr<T>>, __tree<Ptr<T>, less<Ptr<T>>, allocator<Ptr<T>>>>,
    pub _of: PhantomData<T>,
}

impl<T: Copy> LiveSet<T> {
    #[inline]
    pub unsafe fn construct(&self) { self.set.construct(); }

    #[inline]
    pub unsafe fn destroy(&self) { self.set.destroy(); }

    #[inline]
    pub unsafe fn add(&self, new_entry: Ptr<T>)
    where
        unique_ptr_2<__tree_node<Ptr<T>, Ptr<T>>, __tree_node_destructor<allocator<__tree_node<Ptr<T>, Ptr<T>>>>>:
            rt::Destroy,
        __tree<Ptr<T>, less<Ptr<T>>, allocator<Ptr<T>>>: FindEqual<Ptr<T>>,
        Ptr<Ptr<T>>: ConstructAtChunkSourceChunk<Ptr<T>, Ptr<Ptr<T>>, 0, 0, false>,
    {
        check!(!self.contains(new_entry), c"!Contains(new_entry)");
        self.set.insert_copy_2(new_entry.p());
    }

    #[inline]
    pub unsafe fn remove(&self, old_entry: Ptr<T>)
    where
        __tree<Ptr<T>, less<Ptr<T>>, allocator<Ptr<T>>>: FindEqual<Ptr<T>>,
    {
        check!(self.contains(old_entry), c"Contains(old_entry)");
        self.set.erase_value::<__tree_node<Ptr<T>, Ptr<T>>>(old_entry.p());
    }

    #[inline]
    pub unsafe fn check_contains_all(&self, vector: Ptr<ZoneVector<T>>)
    where
        __tree<Ptr<T>, less<Ptr<T>>, allocator<Ptr<T>>>: FindEqual<Ptr<T>>,
    {
        check_eq!(vector.size(), self.set.size(), c"vector.size() == set_.size()");
        let mut m = vector.begin_mut();
        while m != vector.end_mut() {
            check!(self.contains(m), c"Contains(m)");
            m = m.add(1);
        }
    }

    #[inline]
    pub unsafe fn check_empty(&self) {
        check_eq_2!(0, self.set.size(), c"0 == set_.size()");
    }

    #[inline]
    pub unsafe fn contains(&self, entry: Ptr<T>) -> bool
    where
        __tree<Ptr<T>, less<Ptr<T>>, allocator<Ptr<T>>>: FindEqual<Ptr<T>>,
    {
        // std::set::contains is a C++20 extension.
        ne_tree_const_iterator(self.set.find_mut(entry.p()), self.set.end_mut())
    }
}

impl<T: Copy> rt::Destroy for LiveSet<T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut LiveSet<T>) { LiveSet::<T>::destroy(&*this) }
}

pub unsafe fn live_set_copy_assignable() -> Ptr<LiveSet<CopyAssignable>> {
    if STATIC_LIVE_SET_COPY_ASSIGNABLE_GUARD.begin() {
        STATIC_LIVE_SET_COPY_ASSIGNABLE.p().construct();
        rt::at_exit!(STATIC_LIVE_SET_COPY_ASSIGNABLE.p());
        STATIC_LIVE_SET_COPY_ASSIGNABLE_GUARD.end();
    }
    STATIC_LIVE_SET_COPY_ASSIGNABLE.p()
}

pub unsafe fn live_set_move_assignable() -> Ptr<LiveSet<MoveAssignable>> {
    if STATIC_LIVE_SET_MOVE_ASSIGNABLE_GUARD.begin() {
        STATIC_LIVE_SET_MOVE_ASSIGNABLE.p().construct();
        rt::at_exit!(STATIC_LIVE_SET_MOVE_ASSIGNABLE.p());
        STATIC_LIVE_SET_MOVE_ASSIGNABLE_GUARD.end();
    }
    STATIC_LIVE_SET_MOVE_ASSIGNABLE.p()
}

pub unsafe fn live_set_not_assignable() -> Ptr<LiveSet<NotAssignable>> {
    if STATIC_LIVE_SET_NOT_ASSIGNABLE_GUARD.begin() {
        STATIC_LIVE_SET_NOT_ASSIGNABLE.p().construct();
        rt::at_exit!(STATIC_LIVE_SET_NOT_ASSIGNABLE.p());
        STATIC_LIVE_SET_NOT_ASSIGNABLE_GUARD.end();
    }
    STATIC_LIVE_SET_NOT_ASSIGNABLE.p()
}

pub unsafe fn live_set_trivial() -> Ptr<LiveSetTrivial> { STATIC_LIVE_SET_TRIVIAL.p() }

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
    pub unsafe fn check_contains_all(&self, p1: Ptr<ZoneVector<Trivial>>) {}

    #[inline]
    pub unsafe fn check_empty(&self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyAssignable {
    pub id: i32,
}

impl CopyAssignable {
    #[inline]
    pub unsafe fn construct(&self, id: i32) {
        self.m().id = id;
        (*live_set_copy_assignable()).add(self.p());
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        self.m().id = other.id;
        (*live_set_copy_assignable()).add(self.p());
    }

    #[inline]
    pub unsafe fn destroy(&self) { live_set_copy_assignable().remove(self.p()); }

    #[inline]
    pub unsafe fn id(&self) -> i32 { self.id }
}

impl rt::Destroy for CopyAssignable {
    #[inline(always)]
    unsafe fn destroy(this: *mut CopyAssignable) { CopyAssignable::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveAssignable {
    pub id: i32,
}

impl MoveAssignable {
    #[inline]
    pub unsafe fn construct(&self, id: i32) {
        self.m().id = id;
        (*live_set_move_assignable()).add(self.p());
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        self.m().id = other.id;
        (*live_set_move_assignable()).add(self.p());
    }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        self.m().id = other.id;
        (*live_set_move_assignable()).add(self.p());
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().id = other.id;
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) { live_set_move_assignable().remove(self.p()); }

    #[inline]
    pub unsafe fn id(&self) -> i32 { self.id }
}

impl rt::Destroy for MoveAssignable {
    #[inline(always)]
    unsafe fn destroy(this: *mut MoveAssignable) { MoveAssignable::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NotAssignable {
    pub id: i32,
}

impl NotAssignable {
    #[inline]
    pub unsafe fn construct(&self, id: i32) {
        self.m().id = id;
        (*live_set_not_assignable()).add(self.p());
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        self.m().id = other.id;
        (*live_set_not_assignable()).add(self.p());
    }

    #[inline]
    pub unsafe fn destroy(&self) { live_set_not_assignable().remove(self.p()); }

    #[inline]
    pub unsafe fn id(&self) -> i32 { self.id }
}

impl rt::Destroy for NotAssignable {
    #[inline(always)]
    unsafe fn destroy(this: *mut NotAssignable) { NotAssignable::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneVectorTest {
    pub base: TestWithZone,
}

rt::derives!(ZoneVectorTest, base: TestWithZone);

impl ZoneVectorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(ZONE_VECTOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithZone::destroy(self); }

    #[inline]
    pub unsafe fn check_consistency_copy_assignable(
        &self,
        vector: Ptr<ZoneVector<CopyAssignable>>,
        ids: initializer_list<i32>,
    ) {
        live_set_copy_assignable().check_contains_all(vector);
        check_eq!(vector.size(), ids.size(), c"vector.size() == ids.size()");
        let mut it = ids.begin();
        for i in 0..ids.size() {
            let _cmp = *it == vector.index_mut(i).id();
            it = it.add(1);
            rt::check!(_cmp, v8_fatal, c"*it++ == vector[i].id()");
        }
    }

    #[inline]
    pub unsafe fn check_consistency_move_assignable(
        &self,
        vector: Ptr<ZoneVector<MoveAssignable>>,
        ids: initializer_list<i32>,
    ) {
        live_set_move_assignable().check_contains_all(vector);
        check_eq!(vector.size(), ids.size(), c"vector.size() == ids.size()");
        let mut it = ids.begin();
        for i in 0..ids.size() {
            let _cmp = *it == vector.index_mut(i).id();
            it = it.add(1);
            rt::check!(_cmp, v8_fatal, c"*it++ == vector[i].id()");
        }
    }

    #[inline]
    pub unsafe fn check_consistency_not_assignable(
        &self,
        vector: Ptr<ZoneVector<NotAssignable>>,
        ids: initializer_list<i32>,
    ) {
        live_set_not_assignable().check_contains_all(vector);
        check_eq!(vector.size(), ids.size(), c"vector.size() == ids.size()");
        let mut it = ids.begin();
        for i in 0..ids.size() {
            let _cmp = *it == vector.index_mut(i).id();
            it = it.add(1);
            rt::check!(_cmp, v8_fatal, c"*it++ == vector[i].id()");
        }
    }

    #[inline]
    pub unsafe fn check_consistency_trivial(&self, vector: Ptr<ZoneVector<Trivial>>, ids: initializer_list<i32>) {
        live_set_trivial().check_contains_all(vector);
        check_eq!(vector.size(), ids.size(), c"vector.size() == ids.size()");
        let mut it = ids.begin();
        for i in 0..ids.size() {
            let _cmp = *it == vector.index_mut(i).id();
            it = it.add(1);
            rt::check!(_cmp, v8_fatal, c"*it++ == vector[i].id()");
        }
    }

    #[inline]
    pub unsafe fn basic_copy_assignable(&self) {
        {
            // Constructor with definition.
            rt::scoped!(
                ZoneVector<CopyAssignable>,
                v = {
                    rt::object!(t = CopyAssignable::construct(1));
                    ZoneVector::<CopyAssignable>::with_size_and_def_copy_assignable(1, t, self.zone())
                }
            );
            self.check_consistency_copy_assignable(v.p(), initializer_list::<i32>::of(&[1]));
        }
        live_set_copy_assignable().check_empty();
        {
            // Constructor with initializer list.
            rt::scoped!(
                ZoneVector<CopyAssignable>,
                v = {
                    rt::temp!(t, [CopyAssignable; 3]);
                    let a = t.p().cast::<CopyAssignable>();
                    a.construct(1);
                    a.add(1).construct(2);
                    a.add(2).construct(3);
                    ZoneVector::<CopyAssignable>::with_list_copy_assignable(
                        initializer_list::<CopyAssignable>::of(t.live().raw()),
                        self.zone(),
                    )
                }
            );
            self.check_consistency_copy_assignable(v.p(), initializer_list::<i32>::of(&[1, 2, 3]));
        }
        live_set_copy_assignable().check_empty();
        {
            rt::scoped!(
                optional<ZoneVector<CopyAssignable>, OptionalMoveBaseCopyAssignable>,
                v1 = optional::<ZoneVector<CopyAssignable>, OptionalMoveBaseCopyAssignable>::new()
            );
            {
                rt::temp!(t, [CopyAssignable; 3]);
                v1.emplace_with_il(
                    initializer_list::<CopyAssignable>::of(
                        ({
                            let a = t.p().cast::<CopyAssignable>();
                            a.construct(1);
                            a.add(1).construct(2);
                            a.add(2).construct(3);
                            t.live()
                        })
                        .raw(),
                    ),
                    Ptr::to(&mut self.zone()),
                );
            }
            self.check_consistency_copy_assignable(v1.value_mut(), initializer_list::<i32>::of(&[1, 2, 3]));
            {
                // Copy assignment with growth.
                rt::object!(v2 = ZoneVector::<CopyAssignable>::construct_copy(v1.value_mut()));
                __optional_destruct_base::<ZoneVector<CopyAssignable>>::reset_2(&v1.base);
                self.check_consistency_copy_assignable(v2, initializer_list::<i32>::of(&[1, 2, 3]));
            }
            {
                rt::temp!(t, [CopyAssignable; 3]);
                v1.emplace_with_il(
                    initializer_list::<CopyAssignable>::of(
                        ({
                            let a = t.p().cast::<CopyAssignable>();
                            a.construct(1);
                            a.add(1).construct(2);
                            a.add(2).construct(3);
                            t.live()
                        })
                        .raw(),
                    ),
                    Ptr::to(&mut self.zone()),
                );
            }
            self.check_consistency_copy_assignable(v1.value_mut(), initializer_list::<i32>::of(&[1, 2, 3]));
            // Copy assignment without growth.
            rt::scoped!(
                ZoneVector<CopyAssignable>,
                v3 = {
                    rt::temp!(t, [CopyAssignable; 3]);
                    let a = t.p().cast::<CopyAssignable>();
                    a.construct(4);
                    a.add(1).construct(5);
                    a.add(2).construct(6);
                    ZoneVector::<CopyAssignable>::with_list_copy_assignable(
                        initializer_list::<CopyAssignable>::of(t.live().raw()),
                        self.zone(),
                    )
                }
            );
            v3.assign_other_copy_assignable(v1.value_mut());
            __optional_destruct_base::<ZoneVector<CopyAssignable>>::reset_2(&v1.base);
            self.check_consistency_copy_assignable(v3.p(), initializer_list::<i32>::of(&[1, 2, 3]));
            // Move assignment.
            {
                rt::object!(v4 = ZoneVector::<CopyAssignable>::construct_move_copy_assignable(v3.p()));
                self.check_consistency_copy_assignable(v4, initializer_list::<i32>::of(&[1, 2, 3]));
            }
            self.check_consistency_copy_assignable(v3.p(), initializer_list::new());
        }
        live_set_copy_assignable().check_empty();
    }

    #[inline]
    pub unsafe fn basic_move_assignable(&self) {
        {
            // Constructor with definition.
            rt::scoped!(
                ZoneVector<MoveAssignable>,
                v = {
                    rt::object!(t = MoveAssignable::construct(1));
                    ZoneVector::<MoveAssignable>::with_size_and_def_move_assignable(1, t, self.zone())
                }
            );
            self.check_consistency_move_assignable(v.p(), initializer_list::<i32>::of(&[1]));
        }
        live_set_move_assignable().check_empty();
        {
            // Constructor with initializer list.
            rt::scoped!(
                ZoneVector<MoveAssignable>,
                v = {
                    rt::temp!(t, [MoveAssignable; 3]);
                    let a = t.p().cast::<MoveAssignable>();
                    a.construct(1);
                    a.add(1).construct(2);
                    a.add(2).construct(3);
                    ZoneVector::<MoveAssignable>::with_list_move_assignable(
                        initializer_list::<MoveAssignable>::of(t.live().raw()),
                        self.zone(),
                    )
                }
            );
            self.check_consistency_move_assignable(v.p(), initializer_list::<i32>::of(&[1, 2, 3]));
        }
        live_set_move_assignable().check_empty();
        {
            rt::scoped!(
                optional<ZoneVector<MoveAssignable>, OptionalMoveBaseMoveAssignable>,
                v1 = optional::<ZoneVector<MoveAssignable>, OptionalMoveBaseMoveAssignable>::new()
            );
            {
                rt::temp!(t, [MoveAssignable; 3]);
                v1.emplace_with_il(
                    initializer_list::<MoveAssignable>::of(
                        ({
                            let a = t.p().cast::<MoveAssignable>();
                            a.construct(1);
                            a.add(1).construct(2);
                            a.add(2).construct(3);
                            t.live()
                        })
                        .raw(),
                    ),
                    Ptr::to(&mut self.zone()),
                );
            }
            self.check_consistency_move_assignable(v1.value_mut(), initializer_list::<i32>::of(&[1, 2, 3]));
            {
                // Copy assignment with growth.
                rt::object!(v2 = ZoneVector::<MoveAssignable>::construct_copy(v1.value_mut()));
                __optional_destruct_base::<ZoneVector<MoveAssignable>>::reset_2(&v1.base);
                self.check_consistency_move_assignable(v2, initializer_list::<i32>::of(&[1, 2, 3]));
            }
            {
                rt::temp!(t, [MoveAssignable; 3]);
                v1.emplace_with_il(
                    initializer_list::<MoveAssignable>::of(
                        ({
                            let a = t.p().cast::<MoveAssignable>();
                            a.construct(1);
                            a.add(1).construct(2);
                            a.add(2).construct(3);
                            t.live()
                        })
                        .raw(),
                    ),
                    Ptr::to(&mut self.zone()),
                );
            }
            self.check_consistency_move_assignable(v1.value_mut(), initializer_list::<i32>::of(&[1, 2, 3]));
            // Copy assignment without growth.
            rt::scoped!(
                ZoneVector<MoveAssignable>,
                v3 = {
                    rt::temp!(t, [MoveAssignable; 3]);
                    let a = t.p().cast::<MoveAssignable>();
                    a.construct(4);
                    a.add(1).construct(5);
                    a.add(2).construct(6);
                    ZoneVector::<MoveAssignable>::with_list_move_assignable(
                        initializer_list::<MoveAssignable>::of(t.live().raw()),
                        self.zone(),
                    )
                }
            );
            v3.assign_other_move_assignable(v1.value_mut());
            __optional_destruct_base::<ZoneVector<MoveAssignable>>::reset_2(&v1.base);
            self.check_consistency_move_assignable(v3.p(), initializer_list::<i32>::of(&[1, 2, 3]));
            // Move assignment.
            {
                rt::object!(v4 = ZoneVector::<MoveAssignable>::construct_move_move_assignable(v3.p()));
                self.check_consistency_move_assignable(v4, initializer_list::<i32>::of(&[1, 2, 3]));
            }
            self.check_consistency_move_assignable(v3.p(), initializer_list::new());
        }
        live_set_move_assignable().check_empty();
    }

    #[inline]
    pub unsafe fn basic_not_assignable(&self) {
        {
            // Constructor with definition.
            rt::scoped!(
                ZoneVector<NotAssignable>,
                v = {
                    rt::object!(t = NotAssignable::construct(1));
                    ZoneVector::<NotAssignable>::with_size_and_def_not_assignable(1, t, self.zone())
                }
            );
            self.check_consistency_not_assignable(v.p(), initializer_list::<i32>::of(&[1]));
        }
        live_set_not_assignable().check_empty();
        {
            // Constructor with initializer list.
            rt::scoped!(
                ZoneVector<NotAssignable>,
                v = {
                    rt::temp!(t, [NotAssignable; 3]);
                    let a = t.p().cast::<NotAssignable>();
                    a.construct(1);
                    a.add(1).construct(2);
                    a.add(2).construct(3);
                    ZoneVector::<NotAssignable>::with_list_not_assignable(
                        initializer_list::<NotAssignable>::of(t.live().raw()),
                        self.zone(),
                    )
                }
            );
            self.check_consistency_not_assignable(v.p(), initializer_list::<i32>::of(&[1, 2, 3]));
        }
        live_set_not_assignable().check_empty();
        {
            rt::scoped!(
                optional<ZoneVector<NotAssignable>, OptionalMoveBaseNotAssignable>,
                v1 = optional::<ZoneVector<NotAssignable>, OptionalMoveBaseNotAssignable>::new()
            );
            {
                rt::temp!(t, [NotAssignable; 3]);
                v1.emplace_with_il(
                    initializer_list::<NotAssignable>::of(
                        ({
                            let a = t.p().cast::<NotAssignable>();
                            a.construct(1);
                            a.add(1).construct(2);
                            a.add(2).construct(3);
                            t.live()
                        })
                        .raw(),
                    ),
                    Ptr::to(&mut self.zone()),
                );
            }
            self.check_consistency_not_assignable(v1.value_mut(), initializer_list::<i32>::of(&[1, 2, 3]));
            {
                // Copy assignment with growth.
                rt::object!(v2 = ZoneVector::<NotAssignable>::construct_copy(v1.value_mut()));
                __optional_destruct_base::<ZoneVector<NotAssignable>>::reset_2(&v1.base);
                self.check_consistency_not_assignable(v2, initializer_list::<i32>::of(&[1, 2, 3]));
            }
            {
                rt::temp!(t, [NotAssignable; 3]);
                v1.emplace_with_il(
                    initializer_list::<NotAssignable>::of(
                        ({
                            let a = t.p().cast::<NotAssignable>();
                            a.construct(1);
                            a.add(1).construct(2);
                            a.add(2).construct(3);
                            t.live()
                        })
                        .raw(),
                    ),
                    Ptr::to(&mut self.zone()),
                );
            }
            self.check_consistency_not_assignable(v1.value_mut(), initializer_list::<i32>::of(&[1, 2, 3]));
            // Copy assignment without growth.
            rt::scoped!(
                ZoneVector<NotAssignable>,
                v3 = {
                    rt::temp!(t, [NotAssignable; 3]);
                    let a = t.p().cast::<NotAssignable>();
                    a.construct(4);
                    a.add(1).construct(5);
                    a.add(2).construct(6);
                    ZoneVector::<NotAssignable>::with_list_not_assignable(
                        initializer_list::<NotAssignable>::of(t.live().raw()),
                        self.zone(),
                    )
                }
            );
            v3.assign_other_not_assignable(v1.value_mut());
            __optional_destruct_base::<ZoneVector<NotAssignable>>::reset_2(&v1.base);
            self.check_consistency_not_assignable(v3.p(), initializer_list::<i32>::of(&[1, 2, 3]));
            // Move assignment.
            {
                rt::object!(v4 = ZoneVector::<NotAssignable>::construct_move_not_assignable(v3.p()));
                self.check_consistency_not_assignable(v4, initializer_list::<i32>::of(&[1, 2, 3]));
            }
            self.check_consistency_not_assignable(v3.p(), initializer_list::new());
        }
        live_set_not_assignable().check_empty();
    }

    #[inline]
    pub unsafe fn basic_trivial(&self) {
        // Constructor with definition.
        let mut v = ZoneVector::with_size_and_def(1, Trivial::new(1), self.zone());
        self.check_consistency_trivial(v.p(), initializer_list::<i32>::of(&[1]));
        live_set_trivial().check_empty();
        // Constructor with initializer list.
        let mut v = ZoneVector::with_list(
            initializer_list::of(&[Trivial::new(1), Trivial::new(2), Trivial::new(3)]),
            self.zone(),
        );
        self.check_consistency_trivial(v.p(), initializer_list::<i32>::of(&[1, 2, 3]));
        live_set_trivial().check_empty();
        {
            rt::scoped!(
                optional<ZoneVector<Trivial>, OptionalMoveBaseTrivial>,
                v1 = optional::<ZoneVector<Trivial>, OptionalMoveBaseTrivial>::new()
            );
            v1.emplace_with_il(
                initializer_list::of(&[Trivial::new(1), Trivial::new(2), Trivial::new(3)]),
                Ptr::to(&mut self.zone()),
            );
            self.check_consistency_trivial(v1.value_mut(), initializer_list::<i32>::of(&[1, 2, 3]));
            {
                // Copy assignment with growth.
                rt::local!(v2 = ZoneVector::<Trivial>::construct_copy(v1.value_mut()));
                __optional_destruct_base::<ZoneVector<Trivial>>::reset(&v1.base);
                self.check_consistency_trivial(v2, initializer_list::<i32>::of(&[1, 2, 3]));
            }
            v1.emplace_with_il(
                initializer_list::of(&[Trivial::new(1), Trivial::new(2), Trivial::new(3)]),
                Ptr::to(&mut self.zone()),
            );
            self.check_consistency_trivial(v1.value_mut(), initializer_list::<i32>::of(&[1, 2, 3]));
            // Copy assignment without growth.
            let mut v3 = ZoneVector::with_list(
                initializer_list::of(&[Trivial::new(4), Trivial::new(5), Trivial::new(6)]),
                self.zone(),
            );
            v3.assign_other(v1.value_mut());
            __optional_destruct_base::<ZoneVector<Trivial>>::reset(&v1.base);
            self.check_consistency_trivial(v3.p(), initializer_list::<i32>::of(&[1, 2, 3]));
            // Move assignment.
            {
                rt::local!(v4 = ZoneVector::<Trivial>::construct_move(v3.p()));
                self.check_consistency_trivial(v4, initializer_list::<i32>::of(&[1, 2, 3]));
            }
            self.check_consistency_trivial(v3.p(), initializer_list::new());
        }
        live_set_trivial().check_empty();
    }

    #[inline]
    pub unsafe fn assign_copy_assignable(&self) {
        {
            // Assign with sufficient capacity.
            rt::scoped!(
                ZoneVector<CopyAssignable>,
                v = {
                    rt::temp!(t, [CopyAssignable; 3]);
                    let a = t.p().cast::<CopyAssignable>();
                    a.construct(1);
                    a.add(1).construct(2);
                    a.add(2).construct(3);
                    ZoneVector::<CopyAssignable>::with_list_copy_assignable(
                        initializer_list::<CopyAssignable>::of(t.live().raw()),
                        self.zone(),
                    )
                }
            );
            {
                rt::object!(t = CopyAssignable::construct(4));
                v.assign_copy_assignable(2, t);
            }
            self.check_consistency_copy_assignable(v.p(), initializer_list::<i32>::of(&[4, 4]));
            // This time, capacity > size.
            {
                rt::object!(t = CopyAssignable::construct(5));
                v.assign_copy_assignable(3, t);
            }
            self.check_consistency_copy_assignable(v.p(), initializer_list::<i32>::of(&[5, 5, 5]));
        }
        {
            // Assign with capacity growth.
            rt::scoped!(
                ZoneVector<CopyAssignable>,
                v = {
                    rt::temp!(t, [CopyAssignable; 1]);
                    t.p().cast::<CopyAssignable>().construct(1);
                    ZoneVector::<CopyAssignable>::with_list_copy_assignable(
                        initializer_list::<CopyAssignable>::of(t.live().raw()),
                        self.zone(),
                    )
                }
            );
            {
                rt::object!(t = CopyAssignable::construct(4));
                v.assign_copy_assignable(2, t);
            }
            self.check_consistency_copy_assignable(v.p(), initializer_list::<i32>::of(&[4, 4]));
        }
        live_set_copy_assignable().check_empty();
    }

    #[inline]
    pub unsafe fn assign_move_assignable(&self) {
        {
            // Assign with sufficient capacity.
            rt::scoped!(
                ZoneVector<MoveAssignable>,
                v = {
                    rt::temp!(t, [MoveAssignable; 3]);
                    let a = t.p().cast::<MoveAssignable>();
                    a.construct(1);
                    a.add(1).construct(2);
                    a.add(2).construct(3);
                    ZoneVector::<MoveAssignable>::with_list_move_assignable(
                        initializer_list::<MoveAssignable>::of(t.live().raw()),
                        self.zone(),
                    )
                }
            );
            {
                rt::object!(t = MoveAssignable::construct(4));
                v.assign_move_assignable(2, t);
            }
            self.check_consistency_move_assignable(v.p(), initializer_list::<i32>::of(&[4, 4]));
            // This time, capacity > size.
            {
                rt::object!(t = MoveAssignable::construct(5));
                v.assign_move_assignable(3, t);
            }
            self.check_consistency_move_assignable(v.p(), initializer_list::<i32>::of(&[5, 5, 5]));
        }
        {
            // Assign with capacity growth.
            rt::scoped!(
                ZoneVector<MoveAssignable>,
                v = {
                    rt::temp!(t, [MoveAssignable; 1]);
                    t.p().cast::<MoveAssignable>().construct(1);
                    ZoneVector::<MoveAssignable>::with_list_move_assignable(
                        initializer_list::<MoveAssignable>::of(t.live().raw()),
                        self.zone(),
                    )
                }
            );
            {
                rt::object!(t = MoveAssignable::construct(4));
                v.assign_move_assignable(2, t);
            }
            self.check_consistency_move_assignable(v.p(), initializer_list::<i32>::of(&[4, 4]));
        }
        live_set_move_assignable().check_empty();
    }

    #[inline]
    pub unsafe fn assign_not_assignable(&self) {
        {
            // Assign with sufficient capacity.
            rt::scoped!(
                ZoneVector<NotAssignable>,
                v = {
                    rt::temp!(t, [NotAssignable; 3]);
                    let a = t.p().cast::<NotAssignable>();
                    a.construct(1);
                    a.add(1).construct(2);
                    a.add(2).construct(3);
                    ZoneVector::<NotAssignable>::with_list_not_assignable(
                        initializer_list::<NotAssignable>::of(t.live().raw()),
                        self.zone(),
                    )
                }
            );
            {
                rt::object!(t = NotAssignable::construct(4));
                v.assign_not_assignable(2, t);
            }
            self.check_consistency_not_assignable(v.p(), initializer_list::<i32>::of(&[4, 4]));
            // This time, capacity > size.
            {
                rt::object!(t = NotAssignable::construct(5));
                v.assign_not_assignable(3, t);
            }
            self.check_consistency_not_assignable(v.p(), initializer_list::<i32>::of(&[5, 5, 5]));
        }
        {
            // Assign with capacity growth.
            rt::scoped!(
                ZoneVector<NotAssignable>,
                v = {
                    rt::temp!(t, [NotAssignable; 1]);
                    t.p().cast::<NotAssignable>().construct(1);
                    ZoneVector::<NotAssignable>::with_list_not_assignable(
                        initializer_list::<NotAssignable>::of(t.live().raw()),
                        self.zone(),
                    )
                }
            );
            {
                rt::object!(t = NotAssignable::construct(4));
                v.assign_not_assignable(2, t);
            }
            self.check_consistency_not_assignable(v.p(), initializer_list::<i32>::of(&[4, 4]));
        }
        live_set_not_assignable().check_empty();
    }

    #[inline]
    pub unsafe fn assign_trivial(&self) {
        // Assign with sufficient capacity.
        let mut v = ZoneVector::with_list(
            initializer_list::of(&[Trivial::new(1), Trivial::new(2), Trivial::new(3)]),
            self.zone(),
        );
        v.assign(2, Ptr::to(&mut Trivial::new(4)));
        self.check_consistency_trivial(v.p(), initializer_list::<i32>::of(&[4, 4]));
        // This time, capacity > size.
        v.assign(3, Ptr::to(&mut Trivial::new(5)));
        self.check_consistency_trivial(v.p(), initializer_list::<i32>::of(&[5, 5, 5]));
        // Assign with capacity growth.
        let mut v = ZoneVector::with_list(initializer_list::of(&[Trivial::new(1)]), self.zone());
        v.assign(2, Ptr::to(&mut Trivial::new(4)));
        self.check_consistency_trivial(v.p(), initializer_list::<i32>::of(&[4, 4]));
        live_set_trivial().check_empty();
    }

    #[inline]
    pub unsafe fn insert_copy_assignable(&self) {
        // Check that we can insert (by iterator) in the right positions.
        {
            rt::scoped!(
                ZoneVector<CopyAssignable>,
                v = {
                    rt::temp!(t, [CopyAssignable; 2]);
                    let a = t.p().cast::<CopyAssignable>();
                    a.construct(2);
                    a.add(1).construct(4);
                    ZoneVector::<CopyAssignable>::with_list_copy_assignable(
                        initializer_list::<CopyAssignable>::of(t.live().raw()),
                        self.zone(),
                    )
                }
            );
            {
                let mut src1 = rt::room!([CopyAssignable; 1]);
                src1.p().cast::<CopyAssignable>().construct(1);
                let _src1 = rt::guard(src1.p());
                let mut src3 = rt::room!([CopyAssignable; 1]);
                src3.p().cast::<CopyAssignable>().construct(3);
                let _src3 = rt::guard(src3.p());
                let mut src5 = rt::room!([CopyAssignable; 1]);
                src5.p().cast::<CopyAssignable>().construct(5);
                let _src5 = rt::guard(src5.p());
                v.insert_copy_assignable(v.at_mut(0), src1.p().cast(), end(src1.p()));
                v.insert_copy_assignable(v.at_mut(2), src3.p().cast(), end(src3.p()));
                v.insert_copy_assignable(v.end_mut(), src5.p().cast(), end(src5.p()));
            }
            self.check_consistency_copy_assignable(v.p(), initializer_list::<i32>::of(&[1, 2, 3, 4, 5]));
        }
        // Check that we can insert (by count) in the right positions.
        {
            rt::scoped!(
                ZoneVector<CopyAssignable>,
                v = {
                    rt::temp!(t, [CopyAssignable; 2]);
                    let a = t.p().cast::<CopyAssignable>();
                    a.construct(2);
                    a.add(1).construct(4);
                    ZoneVector::<CopyAssignable>::with_list_copy_assignable(
                        initializer_list::<CopyAssignable>::of(t.live().raw()),
                        self.zone(),
                    )
                }
            );
            {
                let a = v.at_mut(0);
                rt::object!(t = CopyAssignable::construct(1));
                v.insert_ptr_copy_assignable(a, 1, t);
            }
            {
                let a = v.at_mut(2);
                rt::object!(t = CopyAssignable::construct(3));
                v.insert_ptr_copy_assignable(a, 1, t);
            }
            {
                let a = v.end_mut();
                rt::object!(t = CopyAssignable::construct(5));
                v.insert_ptr_copy_assignable(a, 1, t);
            }
            self.check_consistency_copy_assignable(v.p(), initializer_list::<i32>::of(&[1, 2, 3, 4, 5]));
        }
        // Test the "insufficient capacity" case in PrepareForInsertion.
        {
            rt::scoped!(ZoneVector<CopyAssignable>, v = ZoneVector::<CopyAssignable>::new(self.zone()));
            check_eq_2!(0, v.capacity(), c"0 == v.capacity()");
            {
                let a = v.begin_mut();
                rt::object!(t = CopyAssignable::construct(5));
                v.insert_ptr_copy_assignable(a, 1, t);
            }
            self.check_consistency_copy_assignable(v.p(), initializer_list::<i32>::of(&[5]));
            {
                let mut src = rt::room!([CopyAssignable; 4]);
                src.p().cast::<CopyAssignable>().construct(1);
                src.p().cast::<CopyAssignable>().add(1).construct(2);
                src.p().cast::<CopyAssignable>().add(2).construct(3);
                src.p().cast::<CopyAssignable>().add(3).construct(4);
                let _src = rt::guard(src.p());
                v.insert_copy_assignable(v.begin_mut(), src.p().cast(), end(src.p()));
            }
            self.check_consistency_copy_assignable(v.p(), initializer_list::<i32>::of(&[1, 2, 3, 4, 5]));
        }
        // Test "case 1" of sufficient capacity in PrepareForInsertion.
        {
            rt::scoped!(
                ZoneVector<CopyAssignable>,
                v = {
                    rt::temp!(t, [CopyAssignable; 5]);
                    let a = t.p().cast::<CopyAssignable>();
                    a.construct(1);
                    a.add(1).construct(2);
                    a.add(2).construct(3);
                    a.add(3).construct(4);
                    a.add(4).construct(5);
                    ZoneVector::<CopyAssignable>::with_list_copy_assignable(
                        initializer_list::<CopyAssignable>::of(t.live().raw()),
                        self.zone(),
                    )
                }
            );
            v.reserve(10);
            check_eq_2!(10, v.capacity(), c"10 == v.capacity()");
            self.check_consistency_copy_assignable(v.p(), initializer_list::<i32>::of(&[1, 2, 3, 4, 5]));
            {
                let mut src = rt::room!([CopyAssignable; 4]);
                src.p().cast::<CopyAssignable>().construct(11);
                src.p().cast::<CopyAssignable>().add(1).construct(12);
                src.p().cast::<CopyAssignable>().add(2).construct(13);
                src.p().cast::<CopyAssignable>().add(3).construct(14);
                let _src = rt::guard(src.p());
                v.insert_copy_assignable(v.at_mut(3), src.p().cast(), end(src.p()));
            }
            self.check_consistency_copy_assignable(
                v.p(),
                initializer_list::<i32>::of(&[1, 2, 3, 11, 12, 13, 14, 4, 5]),
            );
        }
        // Test "case 2" of sufficient capacity in PrepareForInsertion.
        {
            rt::scoped!(
                ZoneVector<CopyAssignable>,
                v = {
                    rt::temp!(t, [CopyAssignable; 5]);
                    let a = t.p().cast::<CopyAssignable>();
                    a.construct(1);
                    a.add(1).construct(2);
                    a.add(2).construct(3);
                    a.add(3).construct(4);
                    a.add(4).construct(5);
                    ZoneVector::<CopyAssignable>::with_list_copy_assignable(
                        initializer_list::<CopyAssignable>::of(t.live().raw()),
                        self.zone(),
                    )
                }
            );
            v.reserve(10);
            {
                let mut src = rt::room!([CopyAssignable; 2]);
                src.p().cast::<CopyAssignable>().construct(11);
                src.p().cast::<CopyAssignable>().add(1).construct(12);
                let _src = rt::guard(src.p());
                v.insert_copy_assignable(v.at_mut(2), src.p().cast(), end(src.p()));
            }
            self.check_consistency_copy_assignable(v.p(), initializer_list::<i32>::of(&[1, 2, 11, 12, 3, 4, 5]));
        }
        live_set_copy_assignable().check_empty();
        // For good measure, test the edge case where we're inserting exactly
        // as many elements as we're moving.
        rt::scoped!(
            ZoneVector<CopyAssignable>,
            v = {
                rt::temp!(t, [CopyAssignable; 4]);
                let a = t.p().cast::<CopyAssignable>();
                a.construct(1);
                a.add(1).construct(2);
                a.add(2).construct(3);
                a.add(3).construct(4);
                ZoneVector::<CopyAssignable>::with_list_copy_assignable(
                    initializer_list::<CopyAssignable>::of(t.live().raw()),
                    self.zone(),
                )
            }
        );
        v.reserve(10);
        let mut src = rt::room!([CopyAssignable; 2]);
        src.p().cast::<CopyAssignable>().construct(11);
        src.p().cast::<CopyAssignable>().add(1).construct(12);
        let _src = rt::guard(src.p());
        v.insert_copy_assignable(v.at_mut(2), src.p().cast(), end(src.p()));
    }

    #[inline]
    pub unsafe fn insert_move_assignable(&self) {
        // Check that we can insert (by iterator) in the right positions.
        {
            rt::scoped!(
                ZoneVector<MoveAssignable>,
                v = {
                    rt::temp!(t, [MoveAssignable; 2]);
                    let a = t.p().cast::<MoveAssignable>();
                    a.construct(2);
                    a.add(1).construct(4);
                    ZoneVector::<MoveAssignable>::with_list_move_assignable(
                        initializer_list::<MoveAssignable>::of(t.live().raw()),
                        self.zone(),
                    )
                }
            );
            {
                let mut src1 = rt::room!([MoveAssignable; 1]);
                src1.p().cast::<MoveAssignable>().construct(1);
                let _src1 = rt::guard(src1.p());
                let mut src3 = rt::room!([MoveAssignable; 1]);
                src3.p().cast::<MoveAssignable>().construct(3);
                let _src3 = rt::guard(src3.p());
                let mut src5 = rt::room!([MoveAssignable; 1]);
                src5.p().cast::<MoveAssignable>().construct(5);
                let _src5 = rt::guard(src5.p());
                v.insert_move_assignable(v.at_mut(0), src1.p().cast(), end(src1.p()));
                v.insert_move_assignable(v.at_mut(2), src3.p().cast(), end(src3.p()));
                v.insert_move_assignable(v.end_mut(), src5.p().cast(), end(src5.p()));
            }
            self.check_consistency_move_assignable(v.p(), initializer_list::<i32>::of(&[1, 2, 3, 4, 5]));
        }
        // Check that we can insert (by count) in the right positions.
        {
            rt::scoped!(
                ZoneVector<MoveAssignable>,
                v = {
                    rt::temp!(t, [MoveAssignable; 2]);
                    let a = t.p().cast::<MoveAssignable>();
                    a.construct(2);
                    a.add(1).construct(4);
                    ZoneVector::<MoveAssignable>::with_list_move_assignable(
                        initializer_list::<MoveAssignable>::of(t.live().raw()),
                        self.zone(),
                    )
                }
            );
            {
                let a = v.at_mut(0);
                rt::object!(t = MoveAssignable::construct(1));
                v.insert_ptr_move_assignable(a, 1, t);
            }
            {
                let a = v.at_mut(2);
                rt::object!(t = MoveAssignable::construct(3));
                v.insert_ptr_move_assignable(a, 1, t);
            }
            {
                let a = v.end_mut();
                rt::object!(t = MoveAssignable::construct(5));
                v.insert_ptr_move_assignable(a, 1, t);
            }
            self.check_consistency_move_assignable(v.p(), initializer_list::<i32>::of(&[1, 2, 3, 4, 5]));
        }
        // Test the "insufficient capacity" case in PrepareForInsertion.
        {
            rt::scoped!(ZoneVector<MoveAssignable>, v = ZoneVector::<MoveAssignable>::new(self.zone()));
            check_eq_2!(0, v.capacity(), c"0 == v.capacity()");
            {
                let a = v.begin_mut();
                rt::object!(t = MoveAssignable::construct(5));
                v.insert_ptr_move_assignable(a, 1, t);
            }
            self.check_consistency_move_assignable(v.p(), initializer_list::<i32>::of(&[5]));
            {
                let mut src = rt::room!([MoveAssignable; 4]);
                src.p().cast::<MoveAssignable>().construct(1);
                src.p().cast::<MoveAssignable>().add(1).construct(2);
                src.p().cast::<MoveAssignable>().add(2).construct(3);
                src.p().cast::<MoveAssignable>().add(3).construct(4);
                let _src = rt::guard(src.p());
                v.insert_move_assignable(v.begin_mut(), src.p().cast(), end(src.p()));
            }
            self.check_consistency_move_assignable(v.p(), initializer_list::<i32>::of(&[1, 2, 3, 4, 5]));
        }
        // Test "case 1" of sufficient capacity in PrepareForInsertion.
        {
            rt::scoped!(
                ZoneVector<MoveAssignable>,
                v = {
                    rt::temp!(t, [MoveAssignable; 5]);
                    let a = t.p().cast::<MoveAssignable>();
                    a.construct(1);
                    a.add(1).construct(2);
                    a.add(2).construct(3);
                    a.add(3).construct(4);
                    a.add(4).construct(5);
                    ZoneVector::<MoveAssignable>::with_list_move_assignable(
                        initializer_list::<MoveAssignable>::of(t.live().raw()),
                        self.zone(),
                    )
                }
            );
            v.reserve(10);
            check_eq_2!(10, v.capacity(), c"10 == v.capacity()");
            self.check_consistency_move_assignable(v.p(), initializer_list::<i32>::of(&[1, 2, 3, 4, 5]));
            {
                let mut src = rt::room!([MoveAssignable; 4]);
                src.p().cast::<MoveAssignable>().construct(11);
                src.p().cast::<MoveAssignable>().add(1).construct(12);
                src.p().cast::<MoveAssignable>().add(2).construct(13);
                src.p().cast::<MoveAssignable>().add(3).construct(14);
                let _src = rt::guard(src.p());
                v.insert_move_assignable(v.at_mut(3), src.p().cast(), end(src.p()));
            }
            self.check_consistency_move_assignable(
                v.p(),
                initializer_list::<i32>::of(&[1, 2, 3, 11, 12, 13, 14, 4, 5]),
            );
        }
        // Test "case 2" of sufficient capacity in PrepareForInsertion.
        {
            rt::scoped!(
                ZoneVector<MoveAssignable>,
                v = {
                    rt::temp!(t, [MoveAssignable; 5]);
                    let a = t.p().cast::<MoveAssignable>();
                    a.construct(1);
                    a.add(1).construct(2);
                    a.add(2).construct(3);
                    a.add(3).construct(4);
                    a.add(4).construct(5);
                    ZoneVector::<MoveAssignable>::with_list_move_assignable(
                        initializer_list::<MoveAssignable>::of(t.live().raw()),
                        self.zone(),
                    )
                }
            );
            v.reserve(10);
            {
                let mut src = rt::room!([MoveAssignable; 2]);
                src.p().cast::<MoveAssignable>().construct(11);
                src.p().cast::<MoveAssignable>().add(1).construct(12);
                let _src = rt::guard(src.p());
                v.insert_move_assignable(v.at_mut(2), src.p().cast(), end(src.p()));
            }
            self.check_consistency_move_assignable(v.p(), initializer_list::<i32>::of(&[1, 2, 11, 12, 3, 4, 5]));
        }
        live_set_move_assignable().check_empty();
        // For good measure, test the edge case where we're inserting exactly
        // as many elements as we're moving.
        rt::scoped!(
            ZoneVector<MoveAssignable>,
            v = {
                rt::temp!(t, [MoveAssignable; 4]);
                let a = t.p().cast::<MoveAssignable>();
                a.construct(1);
                a.add(1).construct(2);
                a.add(2).construct(3);
                a.add(3).construct(4);
                ZoneVector::<MoveAssignable>::with_list_move_assignable(
                    initializer_list::<MoveAssignable>::of(t.live().raw()),
                    self.zone(),
                )
            }
        );
        v.reserve(10);
        let mut src = rt::room!([MoveAssignable; 2]);
        src.p().cast::<MoveAssignable>().construct(11);
        src.p().cast::<MoveAssignable>().add(1).construct(12);
        let _src = rt::guard(src.p());
        v.insert_move_assignable(v.at_mut(2), src.p().cast(), end(src.p()));
    }

    #[inline]
    pub unsafe fn insert_not_assignable(&self) {
        // Check that we can insert (by iterator) in the right positions.
        {
            rt::scoped!(
                ZoneVector<NotAssignable>,
                v = {
                    rt::temp!(t, [NotAssignable; 2]);
                    let a = t.p().cast::<NotAssignable>();
                    a.construct(2);
                    a.add(1).construct(4);
                    ZoneVector::<NotAssignable>::with_list_not_assignable(
                        initializer_list::<NotAssignable>::of(t.live().raw()),
                        self.zone(),
                    )
                }
            );
            {
                let mut src1 = rt::room!([NotAssignable; 1]);
                src1.p().cast::<NotAssignable>().construct(1);
                let _src1 = rt::guard(src1.p());
                let mut src3 = rt::room!([NotAssignable; 1]);
                src3.p().cast::<NotAssignable>().construct(3);
                let _src3 = rt::guard(src3.p());
                let mut src5 = rt::room!([NotAssignable; 1]);
                src5.p().cast::<NotAssignable>().construct(5);
                let _src5 = rt::guard(src5.p());
                v.insert_not_assignable(v.at_mut(0), src1.p().cast(), end(src1.p()));
                v.insert_not_assignable(v.at_mut(2), src3.p().cast(), end(src3.p()));
                v.insert_not_assignable(v.end_mut(), src5.p().cast(), end(src5.p()));
            }
            self.check_consistency_not_assignable(v.p(), initializer_list::<i32>::of(&[1, 2, 3, 4, 5]));
        }
        // Check that we can insert (by count) in the right positions.
        {
            rt::scoped!(
                ZoneVector<NotAssignable>,
                v = {
                    rt::temp!(t, [NotAssignable; 2]);
                    let a = t.p().cast::<NotAssignable>();
                    a.construct(2);
                    a.add(1).construct(4);
                    ZoneVector::<NotAssignable>::with_list_not_assignable(
                        initializer_list::<NotAssignable>::of(t.live().raw()),
                        self.zone(),
                    )
                }
            );
            {
                let a = v.at_mut(0);
                rt::object!(t = NotAssignable::construct(1));
                v.insert_ptr_not_assignable(a, 1, t);
            }
            {
                let a = v.at_mut(2);
                rt::object!(t = NotAssignable::construct(3));
                v.insert_ptr_not_assignable(a, 1, t);
            }
            {
                let a = v.end_mut();
                rt::object!(t = NotAssignable::construct(5));
                v.insert_ptr_not_assignable(a, 1, t);
            }
            self.check_consistency_not_assignable(v.p(), initializer_list::<i32>::of(&[1, 2, 3, 4, 5]));
        }
        // Test the "insufficient capacity" case in PrepareForInsertion.
        {
            rt::scoped!(ZoneVector<NotAssignable>, v = ZoneVector::<NotAssignable>::new(self.zone()));
            check_eq_2!(0, v.capacity(), c"0 == v.capacity()");
            {
                let a = v.begin_mut();
                rt::object!(t = NotAssignable::construct(5));
                v.insert_ptr_not_assignable(a, 1, t);
            }
            self.check_consistency_not_assignable(v.p(), initializer_list::<i32>::of(&[5]));
            {
                let mut src = rt::room!([NotAssignable; 4]);
                src.p().cast::<NotAssignable>().construct(1);
                src.p().cast::<NotAssignable>().add(1).construct(2);
                src.p().cast::<NotAssignable>().add(2).construct(3);
                src.p().cast::<NotAssignable>().add(3).construct(4);
                let _src = rt::guard(src.p());
                v.insert_not_assignable(v.begin_mut(), src.p().cast(), end(src.p()));
            }
            self.check_consistency_not_assignable(v.p(), initializer_list::<i32>::of(&[1, 2, 3, 4, 5]));
        }
        // Test "case 1" of sufficient capacity in PrepareForInsertion.
        {
            rt::scoped!(
                ZoneVector<NotAssignable>,
                v = {
                    rt::temp!(t, [NotAssignable; 5]);
                    let a = t.p().cast::<NotAssignable>();
                    a.construct(1);
                    a.add(1).construct(2);
                    a.add(2).construct(3);
                    a.add(3).construct(4);
                    a.add(4).construct(5);
                    ZoneVector::<NotAssignable>::with_list_not_assignable(
                        initializer_list::<NotAssignable>::of(t.live().raw()),
                        self.zone(),
                    )
                }
            );
            v.reserve(10);
            check_eq_2!(10, v.capacity(), c"10 == v.capacity()");
            self.check_consistency_not_assignable(v.p(), initializer_list::<i32>::of(&[1, 2, 3, 4, 5]));
            {
                let mut src = rt::room!([NotAssignable; 4]);
                src.p().cast::<NotAssignable>().construct(11);
                src.p().cast::<NotAssignable>().add(1).construct(12);
                src.p().cast::<NotAssignable>().add(2).construct(13);
                src.p().cast::<NotAssignable>().add(3).construct(14);
                let _src = rt::guard(src.p());
                v.insert_not_assignable(v.at_mut(3), src.p().cast(), end(src.p()));
            }
            self.check_consistency_not_assignable(v.p(), initializer_list::<i32>::of(&[1, 2, 3, 11, 12, 13, 14, 4, 5]));
        }
        // Test "case 2" of sufficient capacity in PrepareForInsertion.
        {
            rt::scoped!(
                ZoneVector<NotAssignable>,
                v = {
                    rt::temp!(t, [NotAssignable; 5]);
                    let a = t.p().cast::<NotAssignable>();
                    a.construct(1);
                    a.add(1).construct(2);
                    a.add(2).construct(3);
                    a.add(3).construct(4);
                    a.add(4).construct(5);
                    ZoneVector::<NotAssignable>::with_list_not_assignable(
                        initializer_list::<NotAssignable>::of(t.live().raw()),
                        self.zone(),
                    )
                }
            );
            v.reserve(10);
            {
                let mut src = rt::room!([NotAssignable; 2]);
                src.p().cast::<NotAssignable>().construct(11);
                src.p().cast::<NotAssignable>().add(1).construct(12);
                let _src = rt::guard(src.p());
                v.insert_not_assignable(v.at_mut(2), src.p().cast(), end(src.p()));
            }
            self.check_consistency_not_assignable(v.p(), initializer_list::<i32>::of(&[1, 2, 11, 12, 3, 4, 5]));
        }
        live_set_not_assignable().check_empty();
        // For good measure, test the edge case where we're inserting exactly
        // as many elements as we're moving.
        rt::scoped!(
            ZoneVector<NotAssignable>,
            v = {
                rt::temp!(t, [NotAssignable; 4]);
                let a = t.p().cast::<NotAssignable>();
                a.construct(1);
                a.add(1).construct(2);
                a.add(2).construct(3);
                a.add(3).construct(4);
                ZoneVector::<NotAssignable>::with_list_not_assignable(
                    initializer_list::<NotAssignable>::of(t.live().raw()),
                    self.zone(),
                )
            }
        );
        v.reserve(10);
        let mut src = rt::room!([NotAssignable; 2]);
        src.p().cast::<NotAssignable>().construct(11);
        src.p().cast::<NotAssignable>().add(1).construct(12);
        let _src = rt::guard(src.p());
        v.insert_not_assignable(v.at_mut(2), src.p().cast(), end(src.p()));
    }

    #[inline]
    pub unsafe fn insert_trivial(&self) {
        // Check that we can insert (by iterator) in the right positions.
        let mut v = ZoneVector::with_list(initializer_list::of(&[Trivial::new(2), Trivial::new(4)]), self.zone());
        {
            let mut src1: [Trivial; 1] = [Trivial::new(1)];
            let mut src3: [Trivial; 1] = [Trivial::new(3)];
            let mut src5: [Trivial; 1] = [Trivial::new(5)];
            v.insert(v.at_mut(0), src1.p().cast(), end(src1.p()));
            v.insert(v.at_mut(2), src3.p().cast(), end(src3.p()));
            v.insert(v.end_mut(), src5.p().cast(), end(src5.p()));
        }
        self.check_consistency_trivial(v.p(), initializer_list::<i32>::of(&[1, 2, 3, 4, 5]));
        // Check that we can insert (by count) in the right positions.
        let mut v = ZoneVector::with_list(initializer_list::of(&[Trivial::new(2), Trivial::new(4)]), self.zone());
        v.insert_ptr(v.at_mut(0), 1, Ptr::to(&mut Trivial::new(1)));
        v.insert_ptr(v.at_mut(2), 1, Ptr::to(&mut Trivial::new(3)));
        v.insert_ptr(v.end_mut(), 1, Ptr::to(&mut Trivial::new(5)));
        self.check_consistency_trivial(v.p(), initializer_list::<i32>::of(&[1, 2, 3, 4, 5]));
        // Test the "insufficient capacity" case in PrepareForInsertion.
        let mut v = ZoneVector::<Trivial>::new(self.zone());
        check_eq_2!(0, v.capacity(), c"0 == v.capacity()");
        v.insert_ptr(v.begin_mut(), 1, Ptr::to(&mut Trivial::new(5)));
        self.check_consistency_trivial(v.p(), initializer_list::<i32>::of(&[5]));
        {
            let mut src: [Trivial; 4] = [Trivial::new(1), Trivial::new(2), Trivial::new(3), Trivial::new(4)];
            v.insert(v.begin_mut(), src.p().cast(), end(src.p()));
        }
        self.check_consistency_trivial(v.p(), initializer_list::<i32>::of(&[1, 2, 3, 4, 5]));
        // Test "case 1" of sufficient capacity in PrepareForInsertion.
        let mut v = ZoneVector::with_list(
            initializer_list::of(&[
                Trivial::new(1),
                Trivial::new(2),
                Trivial::new(3),
                Trivial::new(4),
                Trivial::new(5),
            ]),
            self.zone(),
        );
        v.reserve(10);
        check_eq_2!(10, v.capacity(), c"10 == v.capacity()");
        self.check_consistency_trivial(v.p(), initializer_list::<i32>::of(&[1, 2, 3, 4, 5]));
        {
            let mut src: [Trivial; 4] = [Trivial::new(11), Trivial::new(12), Trivial::new(13), Trivial::new(14)];
            v.insert(v.at_mut(3), src.p().cast(), end(src.p()));
        }
        self.check_consistency_trivial(v.p(), initializer_list::<i32>::of(&[1, 2, 3, 11, 12, 13, 14, 4, 5]));
        // Test "case 2" of sufficient capacity in PrepareForInsertion.
        let mut v = ZoneVector::with_list(
            initializer_list::of(&[
                Trivial::new(1),
                Trivial::new(2),
                Trivial::new(3),
                Trivial::new(4),
                Trivial::new(5),
            ]),
            self.zone(),
        );
        v.reserve(10);
        {
            let mut src: [Trivial; 2] = [Trivial::new(11), Trivial::new(12)];
            v.insert(v.at_mut(2), src.p().cast(), end(src.p()));
        }
        self.check_consistency_trivial(v.p(), initializer_list::<i32>::of(&[1, 2, 11, 12, 3, 4, 5]));
        live_set_trivial().check_empty();
        // For good measure, test the edge case where we're inserting exactly
        // as many elements as we're moving.
        let mut v = ZoneVector::with_list(
            initializer_list::of(&[Trivial::new(1), Trivial::new(2), Trivial::new(3), Trivial::new(4)]),
            self.zone(),
        );
        v.reserve(10);
        let mut src: [Trivial; 2] = [Trivial::new(11), Trivial::new(12)];
        v.insert(v.at_mut(2), src.p().cast(), end(src.p()));
    }

    #[inline]
    pub unsafe fn erase_copy_assignable(&self) {
        // Erase one element.
        {
            rt::scoped!(
                ZoneVector<CopyAssignable>,
                v = {
                    rt::temp!(t, [CopyAssignable; 3]);
                    let a = t.p().cast::<CopyAssignable>();
                    a.construct(1);
                    a.add(1).construct(2);
                    a.add(2).construct(3);
                    ZoneVector::<CopyAssignable>::with_list_copy_assignable(
                        initializer_list::<CopyAssignable>::of(t.live().raw()),
                        self.zone(),
                    )
                }
            );
            v.erase(v.at_mut(1));
            self.check_consistency_copy_assignable(v.p(), initializer_list::<i32>::of(&[1, 3]));
        }
        // Erase a range.
        {
            rt::scoped!(
                ZoneVector<CopyAssignable>,
                v = {
                    rt::temp!(t, [CopyAssignable; 4]);
                    let a = t.p().cast::<CopyAssignable>();
                    a.construct(1);
                    a.add(1).construct(2);
                    a.add(2).construct(3);
                    a.add(3).construct(4);
                    ZoneVector::<CopyAssignable>::with_list_copy_assignable(
                        initializer_list::<CopyAssignable>::of(t.live().raw()),
                        self.zone(),
                    )
                }
            );
            v.erase_with_last(v.at_mut(1), v.at_mut(3));
            self.check_consistency_copy_assignable(v.p(), initializer_list::<i32>::of(&[1, 4]));
        }
        // Erase first element.
        {
            rt::scoped!(
                ZoneVector<CopyAssignable>,
                v = {
                    rt::temp!(t, [CopyAssignable; 3]);
                    let a = t.p().cast::<CopyAssignable>();
                    a.construct(1);
                    a.add(1).construct(2);
                    a.add(2).construct(3);
                    ZoneVector::<CopyAssignable>::with_list_copy_assignable(
                        initializer_list::<CopyAssignable>::of(t.live().raw()),
                        self.zone(),
                    )
                }
            );
            v.erase(v.begin_mut());
            self.check_consistency_copy_assignable(v.p(), initializer_list::<i32>::of(&[2, 3]));
        }
        // Erase last element.
        {
            rt::scoped!(
                ZoneVector<CopyAssignable>,
                v = {
                    rt::temp!(t, [CopyAssignable; 3]);
                    let a = t.p().cast::<CopyAssignable>();
                    a.construct(1);
                    a.add(1).construct(2);
                    a.add(2).construct(3);
                    ZoneVector::<CopyAssignable>::with_list_copy_assignable(
                        initializer_list::<CopyAssignable>::of(t.live().raw()),
                        self.zone(),
                    )
                }
            );
            v.erase(v.at_mut(2));
            self.check_consistency_copy_assignable(v.p(), initializer_list::<i32>::of(&[1, 2]));
        }
        // Erase nothing (empty range).
        {
            rt::scoped!(
                ZoneVector<CopyAssignable>,
                v = {
                    rt::temp!(t, [CopyAssignable; 3]);
                    let a = t.p().cast::<CopyAssignable>();
                    a.construct(1);
                    a.add(1).construct(2);
                    a.add(2).construct(3);
                    ZoneVector::<CopyAssignable>::with_list_copy_assignable(
                        initializer_list::<CopyAssignable>::of(t.live().raw()),
                        self.zone(),
                    )
                }
            );
            v.erase_with_last(v.begin_mut(), v.begin_mut());
            self.check_consistency_copy_assignable(v.p(), initializer_list::<i32>::of(&[1, 2, 3]));
            v.erase_with_last(v.at_mut(1), v.at_mut(1));
            self.check_consistency_copy_assignable(v.p(), initializer_list::<i32>::of(&[1, 2, 3]));
            v.erase_with_last(v.end_mut(), v.end_mut());
            self.check_consistency_copy_assignable(v.p(), initializer_list::<i32>::of(&[1, 2, 3]));
        }
        live_set_copy_assignable().check_empty();
    }

    #[inline]
    pub unsafe fn erase_move_assignable(&self) {
        // Erase one element.
        {
            rt::scoped!(
                ZoneVector<MoveAssignable>,
                v = {
                    rt::temp!(t, [MoveAssignable; 3]);
                    let a = t.p().cast::<MoveAssignable>();
                    a.construct(1);
                    a.add(1).construct(2);
                    a.add(2).construct(3);
                    ZoneVector::<MoveAssignable>::with_list_move_assignable(
                        initializer_list::<MoveAssignable>::of(t.live().raw()),
                        self.zone(),
                    )
                }
            );
            v.erase(v.at_mut(1));
            self.check_consistency_move_assignable(v.p(), initializer_list::<i32>::of(&[1, 3]));
        }
        // Erase a range.
        {
            rt::scoped!(
                ZoneVector<MoveAssignable>,
                v = {
                    rt::temp!(t, [MoveAssignable; 4]);
                    let a = t.p().cast::<MoveAssignable>();
                    a.construct(1);
                    a.add(1).construct(2);
                    a.add(2).construct(3);
                    a.add(3).construct(4);
                    ZoneVector::<MoveAssignable>::with_list_move_assignable(
                        initializer_list::<MoveAssignable>::of(t.live().raw()),
                        self.zone(),
                    )
                }
            );
            v.erase_with_last(v.at_mut(1), v.at_mut(3));
            self.check_consistency_move_assignable(v.p(), initializer_list::<i32>::of(&[1, 4]));
        }
        // Erase first element.
        {
            rt::scoped!(
                ZoneVector<MoveAssignable>,
                v = {
                    rt::temp!(t, [MoveAssignable; 3]);
                    let a = t.p().cast::<MoveAssignable>();
                    a.construct(1);
                    a.add(1).construct(2);
                    a.add(2).construct(3);
                    ZoneVector::<MoveAssignable>::with_list_move_assignable(
                        initializer_list::<MoveAssignable>::of(t.live().raw()),
                        self.zone(),
                    )
                }
            );
            v.erase(v.begin_mut());
            self.check_consistency_move_assignable(v.p(), initializer_list::<i32>::of(&[2, 3]));
        }
        // Erase last element.
        {
            rt::scoped!(
                ZoneVector<MoveAssignable>,
                v = {
                    rt::temp!(t, [MoveAssignable; 3]);
                    let a = t.p().cast::<MoveAssignable>();
                    a.construct(1);
                    a.add(1).construct(2);
                    a.add(2).construct(3);
                    ZoneVector::<MoveAssignable>::with_list_move_assignable(
                        initializer_list::<MoveAssignable>::of(t.live().raw()),
                        self.zone(),
                    )
                }
            );
            v.erase(v.at_mut(2));
            self.check_consistency_move_assignable(v.p(), initializer_list::<i32>::of(&[1, 2]));
        }
        // Erase nothing (empty range).
        {
            rt::scoped!(
                ZoneVector<MoveAssignable>,
                v = {
                    rt::temp!(t, [MoveAssignable; 3]);
                    let a = t.p().cast::<MoveAssignable>();
                    a.construct(1);
                    a.add(1).construct(2);
                    a.add(2).construct(3);
                    ZoneVector::<MoveAssignable>::with_list_move_assignable(
                        initializer_list::<MoveAssignable>::of(t.live().raw()),
                        self.zone(),
                    )
                }
            );
            v.erase_with_last(v.begin_mut(), v.begin_mut());
            self.check_consistency_move_assignable(v.p(), initializer_list::<i32>::of(&[1, 2, 3]));
            v.erase_with_last(v.at_mut(1), v.at_mut(1));
            self.check_consistency_move_assignable(v.p(), initializer_list::<i32>::of(&[1, 2, 3]));
            v.erase_with_last(v.end_mut(), v.end_mut());
            self.check_consistency_move_assignable(v.p(), initializer_list::<i32>::of(&[1, 2, 3]));
        }
        live_set_move_assignable().check_empty();
    }

    #[inline]
    pub unsafe fn erase_not_assignable(&self) {
        // Erase one element.
        {
            rt::scoped!(
                ZoneVector<NotAssignable>,
                v = {
                    rt::temp!(t, [NotAssignable; 3]);
                    let a = t.p().cast::<NotAssignable>();
                    a.construct(1);
                    a.add(1).construct(2);
                    a.add(2).construct(3);
                    ZoneVector::<NotAssignable>::with_list_not_assignable(
                        initializer_list::<NotAssignable>::of(t.live().raw()),
                        self.zone(),
                    )
                }
            );
            v.erase(v.at_mut(1));
            self.check_consistency_not_assignable(v.p(), initializer_list::<i32>::of(&[1, 3]));
        }
        // Erase a range.
        {
            rt::scoped!(
                ZoneVector<NotAssignable>,
                v = {
                    rt::temp!(t, [NotAssignable; 4]);
                    let a = t.p().cast::<NotAssignable>();
                    a.construct(1);
                    a.add(1).construct(2);
                    a.add(2).construct(3);
                    a.add(3).construct(4);
                    ZoneVector::<NotAssignable>::with_list_not_assignable(
                        initializer_list::<NotAssignable>::of(t.live().raw()),
                        self.zone(),
                    )
                }
            );
            v.erase_with_last(v.at_mut(1), v.at_mut(3));
            self.check_consistency_not_assignable(v.p(), initializer_list::<i32>::of(&[1, 4]));
        }
        // Erase first element.
        {
            rt::scoped!(
                ZoneVector<NotAssignable>,
                v = {
                    rt::temp!(t, [NotAssignable; 3]);
                    let a = t.p().cast::<NotAssignable>();
                    a.construct(1);
                    a.add(1).construct(2);
                    a.add(2).construct(3);
                    ZoneVector::<NotAssignable>::with_list_not_assignable(
                        initializer_list::<NotAssignable>::of(t.live().raw()),
                        self.zone(),
                    )
                }
            );
            v.erase(v.begin_mut());
            self.check_consistency_not_assignable(v.p(), initializer_list::<i32>::of(&[2, 3]));
        }
        // Erase last element.
        {
            rt::scoped!(
                ZoneVector<NotAssignable>,
                v = {
                    rt::temp!(t, [NotAssignable; 3]);
                    let a = t.p().cast::<NotAssignable>();
                    a.construct(1);
                    a.add(1).construct(2);
                    a.add(2).construct(3);
                    ZoneVector::<NotAssignable>::with_list_not_assignable(
                        initializer_list::<NotAssignable>::of(t.live().raw()),
                        self.zone(),
                    )
                }
            );
            v.erase(v.at_mut(2));
            self.check_consistency_not_assignable(v.p(), initializer_list::<i32>::of(&[1, 2]));
        }
        // Erase nothing (empty range).
        {
            rt::scoped!(
                ZoneVector<NotAssignable>,
                v = {
                    rt::temp!(t, [NotAssignable; 3]);
                    let a = t.p().cast::<NotAssignable>();
                    a.construct(1);
                    a.add(1).construct(2);
                    a.add(2).construct(3);
                    ZoneVector::<NotAssignable>::with_list_not_assignable(
                        initializer_list::<NotAssignable>::of(t.live().raw()),
                        self.zone(),
                    )
                }
            );
            v.erase_with_last(v.begin_mut(), v.begin_mut());
            self.check_consistency_not_assignable(v.p(), initializer_list::<i32>::of(&[1, 2, 3]));
            v.erase_with_last(v.at_mut(1), v.at_mut(1));
            self.check_consistency_not_assignable(v.p(), initializer_list::<i32>::of(&[1, 2, 3]));
            v.erase_with_last(v.end_mut(), v.end_mut());
            self.check_consistency_not_assignable(v.p(), initializer_list::<i32>::of(&[1, 2, 3]));
        }
        live_set_not_assignable().check_empty();
    }

    #[inline]
    pub unsafe fn erase_trivial(&self) {
        // Erase one element.
        let mut v = ZoneVector::with_list(
            initializer_list::of(&[Trivial::new(1), Trivial::new(2), Trivial::new(3)]),
            self.zone(),
        );
        v.erase(v.at_mut(1));
        self.check_consistency_trivial(v.p(), initializer_list::<i32>::of(&[1, 3]));
        // Erase a range.
        let mut v = ZoneVector::with_list(
            initializer_list::of(&[Trivial::new(1), Trivial::new(2), Trivial::new(3), Trivial::new(4)]),
            self.zone(),
        );
        v.erase_with_last(v.at_mut(1), v.at_mut(3));
        self.check_consistency_trivial(v.p(), initializer_list::<i32>::of(&[1, 4]));
        // Erase first element.
        let mut v = ZoneVector::with_list(
            initializer_list::of(&[Trivial::new(1), Trivial::new(2), Trivial::new(3)]),
            self.zone(),
        );
        v.erase(v.begin_mut());
        self.check_consistency_trivial(v.p(), initializer_list::<i32>::of(&[2, 3]));
        // Erase last element.
        let mut v = ZoneVector::with_list(
            initializer_list::of(&[Trivial::new(1), Trivial::new(2), Trivial::new(3)]),
            self.zone(),
        );
        v.erase(v.at_mut(2));
        self.check_consistency_trivial(v.p(), initializer_list::<i32>::of(&[1, 2]));
        // Erase nothing (empty range).
        let mut v = ZoneVector::with_list(
            initializer_list::of(&[Trivial::new(1), Trivial::new(2), Trivial::new(3)]),
            self.zone(),
        );
        v.erase_with_last(v.begin_mut(), v.begin_mut());
        self.check_consistency_trivial(v.p(), initializer_list::<i32>::of(&[1, 2, 3]));
        v.erase_with_last(v.at_mut(1), v.at_mut(1));
        self.check_consistency_trivial(v.p(), initializer_list::<i32>::of(&[1, 2, 3]));
        v.erase_with_last(v.end_mut(), v.end_mut());
        self.check_consistency_trivial(v.p(), initializer_list::<i32>::of(&[1, 2, 3]));
        live_set_trivial().check_empty();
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
    type_info: ptr::null(),
    slots: ZoneVectorTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneVectorTestBasicTest {
    pub base: ZoneVectorTest,
}

rt::derives!(ZoneVectorTestBasicTest, base: ZoneVectorTest);

impl ZoneVectorTestBasicTest {
    pub unsafe fn test_body(&self) {
        self.basic_trivial();
        self.basic_copy_assignable();
        self.basic_move_assignable();
        self.basic_not_assignable();
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"ZoneVectorTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Basic".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/zone/zone-vector-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    345,
                ))
                .0,
            ),
            get_type_id_zone_vector_test(),
            SuiteApiResolver::<ZoneVectorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/zone/zone-vector-unittest.cc".p(),
                345,
            ),
            SuiteApiResolver::<ZoneVectorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/zone/zone-vector-unittest.cc".p(),
                345,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrZoneVectorTestBasicTest>(TestFactoryImpl::<
                    ZoneVectorTestBasicTest,
                >::new_zone_vector_test_basic_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl ZoneVectorTestBasicTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ZoneVectorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(ZONE_VECTOR_TEST_BASIC_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ZoneVectorTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: ZoneVectorTestBasicTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneVectorTestAssignTest {
    pub base: ZoneVectorTest,
}

rt::derives!(ZoneVectorTestAssignTest, base: ZoneVectorTest);

impl ZoneVectorTestAssignTest {
    pub unsafe fn test_body(&self) {
        self.assign_trivial();
        self.assign_copy_assignable();
        self.assign_move_assignable();
        self.assign_not_assignable();
    }
}

pub static ZONE_VECTOR_TEST_ASSIGN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_zone_vector_test_assign_test_test_info() {
    *ZONE_VECTOR_TEST_ASSIGN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"ZoneVectorTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Assign".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/zone/zone-vector-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    352,
                ))
                .0,
            ),
            get_type_id_zone_vector_test(),
            SuiteApiResolver::<ZoneVectorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/zone/zone-vector-unittest.cc".p(),
                352,
            ),
            SuiteApiResolver::<ZoneVectorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/zone/zone-vector-unittest.cc".p(),
                352,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrZoneVectorTestAssignTest>(TestFactoryImpl::<
                    ZoneVectorTestAssignTest,
                >::new_zone_vector_test_assign_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl ZoneVectorTestAssignTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ZoneVectorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(ZONE_VECTOR_TEST_ASSIGN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ZoneVectorTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: ZoneVectorTestAssignTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneVectorTestInsertTest {
    pub base: ZoneVectorTest,
}

rt::derives!(ZoneVectorTestInsertTest, base: ZoneVectorTest);

impl ZoneVectorTestInsertTest {
    pub unsafe fn test_body(&self) {
        self.insert_trivial();
        self.insert_copy_assignable();
        self.insert_move_assignable();
        self.insert_not_assignable();
    }
}

pub static ZONE_VECTOR_TEST_INSERT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_zone_vector_test_insert_test_test_info() {
    *ZONE_VECTOR_TEST_INSERT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"ZoneVectorTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Insert".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/zone/zone-vector-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    359,
                ))
                .0,
            ),
            get_type_id_zone_vector_test(),
            SuiteApiResolver::<ZoneVectorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/zone/zone-vector-unittest.cc".p(),
                359,
            ),
            SuiteApiResolver::<ZoneVectorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/zone/zone-vector-unittest.cc".p(),
                359,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrZoneVectorTestInsertTest>(TestFactoryImpl::<
                    ZoneVectorTestInsertTest,
                >::new_zone_vector_test_insert_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl ZoneVectorTestInsertTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ZoneVectorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(ZONE_VECTOR_TEST_INSERT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ZoneVectorTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: ZoneVectorTestInsertTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneVectorTestEraseTest {
    pub base: ZoneVectorTest,
}

rt::derives!(ZoneVectorTestEraseTest, base: ZoneVectorTest);

impl ZoneVectorTestEraseTest {
    pub unsafe fn test_body(&self) {
        self.erase_trivial();
        self.erase_copy_assignable();
        self.erase_move_assignable();
        self.erase_not_assignable();
    }
}

pub static ZONE_VECTOR_TEST_ERASE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_zone_vector_test_erase_test_test_info() {
    *ZONE_VECTOR_TEST_ERASE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"ZoneVectorTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Erase".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/zone/zone-vector-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    366,
                ))
                .0,
            ),
            get_type_id_zone_vector_test(),
            SuiteApiResolver::<ZoneVectorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/zone/zone-vector-unittest.cc".p(),
                366,
            ),
            SuiteApiResolver::<ZoneVectorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/zone/zone-vector-unittest.cc".p(),
                366,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrZoneVectorTestEraseTest>(TestFactoryImpl::<
                    ZoneVectorTestEraseTest,
                >::new_zone_vector_test_erase_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl ZoneVectorTestEraseTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ZoneVectorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(ZONE_VECTOR_TEST_ERASE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ZoneVectorTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: ZoneVectorTestEraseTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));
