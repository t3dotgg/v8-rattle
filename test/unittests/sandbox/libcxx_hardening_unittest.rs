// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/sandbox/libcxx-hardening-unittest.cc

use std::ptr;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    UniquePtrLibcxxHardeningTestOptionalNullAccessTest, UniquePtrLibcxxHardeningTestSpanOutOfBoundsTest,
    UniquePtrLibcxxHardeningTestStringViewOutOfBoundsTest, UniquePtrLibcxxHardeningTestVectorOutOfBoundsTest,
    allocator, make_unique,
};
use crate::lib::optional::optional_2;
use crate::lib::span::span;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::vector::vector;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_death_test::assert_death_if_supported;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl, get_type_id_test,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LibcxxHardeningTestVectorOutOfBoundsTest {
    pub base: Test,
}

rt::derives!(LibcxxHardeningTestVectorOutOfBoundsTest, base: Test);

impl LibcxxHardeningTestVectorOutOfBoundsTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        rt::scoped!(vector<i32, allocator<i32>>, v = vector::from_initializer_list(initializer_list::<i32>::of(&[1, 2, 3])));
        assert_death_if_supported!(
            v.index_mut(3),
            Ptr::new(rt::EMPTY.as_ptr()),
            jump,
            c"(void)v[3]",
            c"../../test/unittests/sandbox/libcxx-hardening-unittest.cc",
            26
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LibcxxHardeningTest".p(), rt::zeroed!(allocator<i8>))).0), c"VectorOutOfBounds".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/sandbox/libcxx-hardening-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 24)).0), get_type_id_test(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/libcxx-hardening-unittest.cc".p(), 24), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/libcxx-hardening-unittest.cc".p(), 24), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLibcxxHardeningTestVectorOutOfBoundsTest>(TestFactoryImpl::<LibcxxHardeningTestVectorOutOfBoundsTest>::new_libcxx_hardening_test_vector_out_of_bounds_test())).0).release().cast())
    };
}

impl LibcxxHardeningTestVectorOutOfBoundsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(LIBCXX_HARDENING_TEST_VECTOR_OUT_OF_BOUNDS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LibcxxHardeningTestVectorOutOfBoundsTestVtable {
    pub destroy: unsafe fn(*mut LibcxxHardeningTestVectorOutOfBoundsTest),
    pub delete: unsafe fn(*mut LibcxxHardeningTestVectorOutOfBoundsTest),
    pub set_up: unsafe fn(*mut LibcxxHardeningTestVectorOutOfBoundsTest),
    pub tear_down: unsafe fn(*mut LibcxxHardeningTestVectorOutOfBoundsTest),
    pub test_body: unsafe fn(*mut LibcxxHardeningTestVectorOutOfBoundsTest),
    pub setup: unsafe fn(*mut LibcxxHardeningTestVectorOutOfBoundsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LIBCXX_HARDENING_TEST_VECTOR_OUT_OF_BOUNDS_TEST_VTABLE: rt::Const<(
    rt::VTable<LibcxxHardeningTestVectorOutOfBoundsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LibcxxHardeningTestVectorOutOfBoundsTestVtable {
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
pub struct LibcxxHardeningTestSpanOutOfBoundsTest {
    pub base: Test,
}

rt::derives!(LibcxxHardeningTestSpanOutOfBoundsTest, base: Test);

impl LibcxxHardeningTestSpanOutOfBoundsTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        let mut arr: [i32; 3] = [1, 2, 3];
        let s = span::from_arr(arr.p());
        assert_death_if_supported!(
            s.index(3),
            Ptr::new(rt::EMPTY.as_ptr()),
            jump,
            c"(void)s[3]",
            c"../../test/unittests/sandbox/libcxx-hardening-unittest.cc",
            32
        );
    }
}

pub static LIBCXX_HARDENING_TEST_SPAN_OUT_OF_BOUNDS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_libcxx_hardening_test_span_out_of_bounds_test_test_info() {
    *LIBCXX_HARDENING_TEST_SPAN_OUT_OF_BOUNDS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LibcxxHardeningTest".p(), rt::zeroed!(allocator<i8>))).0), c"SpanOutOfBounds".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/sandbox/libcxx-hardening-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 29)).0), get_type_id_test(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/libcxx-hardening-unittest.cc".p(), 29), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/libcxx-hardening-unittest.cc".p(), 29), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLibcxxHardeningTestSpanOutOfBoundsTest>(TestFactoryImpl::<LibcxxHardeningTestSpanOutOfBoundsTest>::new_libcxx_hardening_test_span_out_of_bounds_test())).0).release().cast())
    };
}

impl LibcxxHardeningTestSpanOutOfBoundsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(LIBCXX_HARDENING_TEST_SPAN_OUT_OF_BOUNDS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LibcxxHardeningTestSpanOutOfBoundsTestVtable {
    pub destroy: unsafe fn(*mut LibcxxHardeningTestSpanOutOfBoundsTest),
    pub delete: unsafe fn(*mut LibcxxHardeningTestSpanOutOfBoundsTest),
    pub set_up: unsafe fn(*mut LibcxxHardeningTestSpanOutOfBoundsTest),
    pub tear_down: unsafe fn(*mut LibcxxHardeningTestSpanOutOfBoundsTest),
    pub test_body: unsafe fn(*mut LibcxxHardeningTestSpanOutOfBoundsTest),
    pub setup: unsafe fn(*mut LibcxxHardeningTestSpanOutOfBoundsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LIBCXX_HARDENING_TEST_SPAN_OUT_OF_BOUNDS_TEST_VTABLE: rt::Const<(
    rt::VTable<LibcxxHardeningTestSpanOutOfBoundsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LibcxxHardeningTestSpanOutOfBoundsTestVtable {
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
pub struct LibcxxHardeningTestOptionalNullAccessTest {
    pub base: Test,
}

rt::derives!(LibcxxHardeningTestOptionalNullAccessTest, base: Test);

impl LibcxxHardeningTestOptionalNullAccessTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        let o = optional_2::<i32>::new();
        assert_death_if_supported!(
            o.deref_mut(),
            Ptr::new(rt::EMPTY.as_ptr()),
            jump,
            c"(void)*o",
            c"../../test/unittests/sandbox/libcxx-hardening-unittest.cc",
            37
        );
    }
}

pub static LIBCXX_HARDENING_TEST_OPTIONAL_NULL_ACCESS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_libcxx_hardening_test_optional_null_access_test_test_info() {
    *LIBCXX_HARDENING_TEST_OPTIONAL_NULL_ACCESS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LibcxxHardeningTest".p(), rt::zeroed!(allocator<i8>))).0), c"OptionalNullAccess".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/sandbox/libcxx-hardening-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 35)).0), get_type_id_test(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/libcxx-hardening-unittest.cc".p(), 35), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/libcxx-hardening-unittest.cc".p(), 35), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLibcxxHardeningTestOptionalNullAccessTest>(TestFactoryImpl::<LibcxxHardeningTestOptionalNullAccessTest>::new_libcxx_hardening_test_optional_null_access_test())).0).release().cast())
    };
}

impl LibcxxHardeningTestOptionalNullAccessTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(LIBCXX_HARDENING_TEST_OPTIONAL_NULL_ACCESS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LibcxxHardeningTestOptionalNullAccessTestVtable {
    pub destroy: unsafe fn(*mut LibcxxHardeningTestOptionalNullAccessTest),
    pub delete: unsafe fn(*mut LibcxxHardeningTestOptionalNullAccessTest),
    pub set_up: unsafe fn(*mut LibcxxHardeningTestOptionalNullAccessTest),
    pub tear_down: unsafe fn(*mut LibcxxHardeningTestOptionalNullAccessTest),
    pub test_body: unsafe fn(*mut LibcxxHardeningTestOptionalNullAccessTest),
    pub setup: unsafe fn(*mut LibcxxHardeningTestOptionalNullAccessTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LIBCXX_HARDENING_TEST_OPTIONAL_NULL_ACCESS_TEST_VTABLE: rt::Const<(
    rt::VTable<LibcxxHardeningTestOptionalNullAccessTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LibcxxHardeningTestOptionalNullAccessTestVtable {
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
pub struct LibcxxHardeningTestStringViewOutOfBoundsTest {
    pub base: Test,
}

rt::derives!(LibcxxHardeningTestStringViewOutOfBoundsTest, base: Test);

impl LibcxxHardeningTestStringViewOutOfBoundsTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        let sv = string_view::of(c"abc");
        assert_death_if_supported!(
            sv.index(3),
            Ptr::new(rt::EMPTY.as_ptr()),
            jump,
            c"(void)sv[3]",
            c"../../test/unittests/sandbox/libcxx-hardening-unittest.cc",
            42
        );
    }
}

pub static LIBCXX_HARDENING_TEST_STRING_VIEW_OUT_OF_BOUNDS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_libcxx_hardening_test_string_view_out_of_bounds_test_test_info() {
    *LIBCXX_HARDENING_TEST_STRING_VIEW_OUT_OF_BOUNDS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LibcxxHardeningTest".p(), rt::zeroed!(allocator<i8>))).0), c"StringViewOutOfBounds".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/sandbox/libcxx-hardening-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 40)).0), get_type_id_test(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/libcxx-hardening-unittest.cc".p(), 40), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/libcxx-hardening-unittest.cc".p(), 40), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLibcxxHardeningTestStringViewOutOfBoundsTest>(TestFactoryImpl::<LibcxxHardeningTestStringViewOutOfBoundsTest>::new_libcxx_hardening_test_string_view_out_of_bounds_test())).0).release().cast())
    };
}

impl LibcxxHardeningTestStringViewOutOfBoundsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(LIBCXX_HARDENING_TEST_STRING_VIEW_OUT_OF_BOUNDS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LibcxxHardeningTestStringViewOutOfBoundsTestVtable {
    pub destroy: unsafe fn(*mut LibcxxHardeningTestStringViewOutOfBoundsTest),
    pub delete: unsafe fn(*mut LibcxxHardeningTestStringViewOutOfBoundsTest),
    pub set_up: unsafe fn(*mut LibcxxHardeningTestStringViewOutOfBoundsTest),
    pub tear_down: unsafe fn(*mut LibcxxHardeningTestStringViewOutOfBoundsTest),
    pub test_body: unsafe fn(*mut LibcxxHardeningTestStringViewOutOfBoundsTest),
    pub setup: unsafe fn(*mut LibcxxHardeningTestStringViewOutOfBoundsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LIBCXX_HARDENING_TEST_STRING_VIEW_OUT_OF_BOUNDS_TEST_VTABLE: rt::Const<(
    rt::VTable<LibcxxHardeningTestStringViewOutOfBoundsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LibcxxHardeningTestStringViewOutOfBoundsTestVtable {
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
