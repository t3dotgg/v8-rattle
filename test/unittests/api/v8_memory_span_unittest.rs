// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/api/v8-memory-span-unittest.cc

use std::ptr;
use crate::lib::array::{array, array_0_3};
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    UniquePtrMemorySpanTestEmptyTest, UniquePtrMemorySpanTestImplicitConversionsTest,
    UniquePtrMemorySpanTestReservedTest, UniquePtrMemorySpanTestSimpleTest, allocator, make_unique,
};
use crate::lib::span::span;
use crate::lib::string::string;
use crate::lib::vector::vector;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{get_test_type_id, make_and_register_test_info};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemorySpanTestSimpleTest {
    pub base: Test,
}

rt::derives!(MemorySpanTestSimpleTest, base: Test);

impl MemorySpanTestSimpleTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(vector<i32, allocator<i32>>, v = vector::from_initializer_list(initializer_list::<i32>::of(&[1, 2, 3, 4, 5, 6, 7, 8, 9, 10])));
        let span = span::<i32>::with_first_i32(v.begin_mut(), v.end_mut());
        let mut count: i32 = 0;
        let mut sum: i32 = 0;
        for i in rt::values(span.begin().__i, span.end().__i) {
            count = count.wrapping_add(1);
            sum = sum.wrapping_add(i);
        }
        expect_eq!(
            Ptr::to(&mut 10),
            count.p(),
            i32,
            i32,
            c"10",
            c"count",
            c"../../test/unittests/api/v8-memory-span-unittest.cc",
            27
        );
        expect_eq_2!(
            Ptr::to(&mut 55),
            sum.p(),
            i32,
            i32,
            c"55",
            c"sum",
            c"../../test/unittests/api/v8-memory-span-unittest.cc",
            28
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"MemorySpanTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Simple".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/api/v8-memory-span-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    17,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/api/v8-memory-span-unittest.cc".p(),
                17,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/v8-memory-span-unittest.cc".p(),
                17,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrMemorySpanTestSimpleTest>(TestFactoryImpl::<
                    MemorySpanTestSimpleTest,
                >::new_memory_span_test_simple_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl MemorySpanTestSimpleTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(MEMORY_SPAN_TEST_SIMPLE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemorySpanTestSimpleTestVtable {
    pub destroy: unsafe fn(*mut MemorySpanTestSimpleTest),
    pub delete: unsafe fn(*mut MemorySpanTestSimpleTest),
    pub set_up: unsafe fn(*mut MemorySpanTestSimpleTest),
    pub tear_down: unsafe fn(*mut MemorySpanTestSimpleTest),
    pub test_body: unsafe fn(*mut MemorySpanTestSimpleTest),
    pub setup: unsafe fn(*mut MemorySpanTestSimpleTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MEMORY_SPAN_TEST_SIMPLE_TEST_VTABLE: rt::Const<(rt::VTable<MemorySpanTestSimpleTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MemorySpanTestSimpleTestVtable {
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
pub struct MemorySpanTestEmptyTest {
    pub base: Test,
}

rt::derives!(MemorySpanTestEmptyTest, base: Test);

impl MemorySpanTestEmptyTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(vector<i32, allocator<i32>>, empty = vector::<i32, allocator<i32>>::new());
        let span = span::<i32>::with_first_i32(empty.begin_mut(), empty.end_mut());
        let mut count: i32 = 0;
        for i in rt::values(span.begin().__i, span.end().__i) {
            count = count.wrapping_add(1);
        }
        expect_eq_2!(
            Ptr::to(&mut 0),
            count.p(),
            i32,
            i32,
            c"0",
            c"count",
            c"../../test/unittests/api/v8-memory-span-unittest.cc",
            40
        );
    }
}

pub static MEMORY_SPAN_TEST_EMPTY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_memory_span_test_empty_test_test_info() {
    *MEMORY_SPAN_TEST_EMPTY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"MemorySpanTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Empty".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/api/v8-memory-span-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    31,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/api/v8-memory-span-unittest.cc".p(),
                31,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/v8-memory-span-unittest.cc".p(),
                31,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrMemorySpanTestEmptyTest>(TestFactoryImpl::<
                    MemorySpanTestEmptyTest,
                >::new_memory_span_test_empty_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl MemorySpanTestEmptyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(MEMORY_SPAN_TEST_EMPTY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemorySpanTestEmptyTestVtable {
    pub destroy: unsafe fn(*mut MemorySpanTestEmptyTest),
    pub delete: unsafe fn(*mut MemorySpanTestEmptyTest),
    pub set_up: unsafe fn(*mut MemorySpanTestEmptyTest),
    pub tear_down: unsafe fn(*mut MemorySpanTestEmptyTest),
    pub test_body: unsafe fn(*mut MemorySpanTestEmptyTest),
    pub setup: unsafe fn(*mut MemorySpanTestEmptyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MEMORY_SPAN_TEST_EMPTY_TEST_VTABLE: rt::Const<(rt::VTable<MemorySpanTestEmptyTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MemorySpanTestEmptyTestVtable {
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
pub struct MemorySpanTestReservedTest {
    pub base: Test,
}

rt::derives!(MemorySpanTestReservedTest, base: Test);

impl MemorySpanTestReservedTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(vector<i32, allocator<i32>>, ready = vector::<i32, allocator<i32>>::new());
        ready.reserve(10);
        let span = span::<i32>::with_first_i32(ready.begin_mut(), ready.end_mut());
        let mut count: i32 = 0;
        for i in rt::values(span.begin().__i, span.end().__i) {
            count = count.wrapping_add(1);
        }
        expect_eq_2!(
            Ptr::to(&mut 0),
            count.p(),
            i32,
            i32,
            c"0",
            c"count",
            c"../../test/unittests/api/v8-memory-span-unittest.cc",
            53
        );
    }
}

pub static MEMORY_SPAN_TEST_RESERVED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_memory_span_test_reserved_test_test_info() {
    *MEMORY_SPAN_TEST_RESERVED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"MemorySpanTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Reserved".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/api/v8-memory-span-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    43,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/api/v8-memory-span-unittest.cc".p(),
                43,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/v8-memory-span-unittest.cc".p(),
                43,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrMemorySpanTestReservedTest>(
                    TestFactoryImpl::<MemorySpanTestReservedTest>::new_memory_span_test_reserved_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl MemorySpanTestReservedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(MEMORY_SPAN_TEST_RESERVED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemorySpanTestReservedTestVtable {
    pub destroy: unsafe fn(*mut MemorySpanTestReservedTest),
    pub delete: unsafe fn(*mut MemorySpanTestReservedTest),
    pub set_up: unsafe fn(*mut MemorySpanTestReservedTest),
    pub tear_down: unsafe fn(*mut MemorySpanTestReservedTest),
    pub test_body: unsafe fn(*mut MemorySpanTestReservedTest),
    pub setup: unsafe fn(*mut MemorySpanTestReservedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MEMORY_SPAN_TEST_RESERVED_TEST_VTABLE: rt::Const<(rt::VTable<MemorySpanTestReservedTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MemorySpanTestReservedTestVtable {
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
pub struct MemorySpanTestImplicitConversionsTest {
    pub base: Test,
}

rt::derives!(MemorySpanTestImplicitConversionsTest, base: Test);

impl MemorySpanTestImplicitConversionsTest {
    pub unsafe fn test_body(&self) {
        let test = |span: Ptr<span<i32>>, expected_count: i32, expected_sum: i32| {
            let mut count: i32 = 0;
            let mut sum: i32 = 0;
            for i in rt::values(span.begin().__i, span.end().__i) {
                count = count.wrapping_add(1);
                sum = sum.wrapping_add(i);
            }
            expect_eq!(
                expected_count.p(),
                count.p(),
                i32,
                i32,
                c"expected_count",
                c"count",
                c"../../test/unittests/api/v8-memory-span-unittest.cc",
                65
            );
            expect_eq_2!(
                expected_sum.p(),
                sum.p(),
                i32,
                i32,
                c"expected_sum",
                c"sum",
                c"../../test/unittests/api/v8-memory-span-unittest.cc",
                66
            );
        };
        {
            let mut a: [i32; 10] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10];
            test(Ptr::to(&mut span::from_arr(a.p())), 10, 55);
        }
        let mut a = array::<i32, 10> { __elems: [1, 2, 3, 4, 5, 6, 7, 8, 9, 10] };
        test(Ptr::to(&mut span::from_array_mut(a.p())), 10, 55);
        {
            rt::scoped!(vector<i32, allocator<i32>>, v = vector::from_initializer_list(initializer_list::<i32>::of(&[1, 2, 3, 4, 5, 6, 7, 8, 9, 10])));
            test(Ptr::to(&mut span::from_value_vector_ref(v.p())), 10, 55);
        }
        {
            let mut empty = rt::room!(array_0_3<i32, 4>);
            test(Ptr::to(&mut span::<i32>::from_array_mut_i32(empty.p())), 0, 0);
        }
        {
            rt::scoped!(vector<i32, allocator<i32>>, empty = vector::<i32, allocator<i32>>::new());
            test(Ptr::to(&mut span::from_value_vector_ref(empty.p())), 0, 0);
        }
        rt::scoped!(vector<i32, allocator<i32>>, ready = vector::<i32, allocator<i32>>::new());
        ready.reserve(10);
        test(Ptr::to(&mut span::from_value_vector_ref(ready.p())), 0, 0);
    }
}

pub static MEMORY_SPAN_TEST_IMPLICIT_CONVERSIONS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_memory_span_test_implicit_conversions_test_test_info() {
    *MEMORY_SPAN_TEST_IMPLICIT_CONVERSIONS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MemorySpanTest".p(), rt::zeroed!(allocator<i8>))).0), c"ImplicitConversions".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/v8-memory-span-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 56)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/api/v8-memory-span-unittest.cc".p(), 56), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/api/v8-memory-span-unittest.cc".p(), 56), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMemorySpanTestImplicitConversionsTest>(TestFactoryImpl::<MemorySpanTestImplicitConversionsTest>::new_memory_span_test_implicit_conversions_test())).0).release().cast())
    };
}

impl MemorySpanTestImplicitConversionsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(MEMORY_SPAN_TEST_IMPLICIT_CONVERSIONS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemorySpanTestImplicitConversionsTestVtable {
    pub destroy: unsafe fn(*mut MemorySpanTestImplicitConversionsTest),
    pub delete: unsafe fn(*mut MemorySpanTestImplicitConversionsTest),
    pub set_up: unsafe fn(*mut MemorySpanTestImplicitConversionsTest),
    pub tear_down: unsafe fn(*mut MemorySpanTestImplicitConversionsTest),
    pub test_body: unsafe fn(*mut MemorySpanTestImplicitConversionsTest),
    pub setup: unsafe fn(*mut MemorySpanTestImplicitConversionsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MEMORY_SPAN_TEST_IMPLICIT_CONVERSIONS_TEST_VTABLE: rt::Const<(
    rt::VTable<MemorySpanTestImplicitConversionsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MemorySpanTestImplicitConversionsTestVtable {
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
