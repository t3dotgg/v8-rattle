// Copyright 2018 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/inspector_protocol/crdtp/span_test.cc

use std::marker::PhantomData;
use std::ptr;
use crate::lib::fwd::DYNAMIC_EXTENT;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::{
    UniquePtrSpanComparisonsByteWiseLexicographicalOrderTest, UniquePtrSpanFromTestFromConstCharAndLiteralTest,
    UniquePtrSpanFromTestFromVectorImplicitTest, UniquePtrSpanFromTestFromVectorUint8AndUint16Test, allocator,
    make_unique,
};
use crate::lib::span::span;
use crate::lib::string::string;
use crate::lib::vector::vector;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_2, expect_false,
    expect_false_2, expect_true,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_printers::FormatForComparisonPtr;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, Construct_27, Construct_28, Construct_29, SuiteApiResolver, TestFactoryImpl, TypeParameterizedTest,
    generate_names,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_type_util::Types;
use crate::third_party::googletest::src::googletest::src::gtest::{get_test_type_id, make_and_register_test_info};
use crate::third_party::inspector_protocol::crdtp::span::{
    span_equals, span_from, span_from_string, span_from_vector, span_less_than,
};
use rt::{Place as _, Ptr, Text as _};

/// =============================================================================
/// span - sequence of bytes
/// =============================================================================
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpanTest<T> {
    pub base: Test,
    pub _of: PhantomData<T>,
}

rt::derives!([T: Copy] SpanTest<T>, base: Test);

impl SpanTest<u8> {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SPAN_TEST_U8_VTABLE));
    }
}

impl<T: Copy> SpanTest<T> {
    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

impl SpanTest<u16> {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SPAN_TEST_U16_VTABLE));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpanTestVtable<T> {
    pub destroy: unsafe fn(*mut SpanTest<T>),
    pub delete: unsafe fn(*mut SpanTest<T>),
    pub set_up: unsafe fn(*mut SpanTest<T>),
    pub tear_down: unsafe fn(*mut SpanTest<T>),
    pub test_body: unsafe fn(*mut SpanTest<T>),
    pub setup: unsafe fn(*mut SpanTest<T>) -> *mut TestSetupShouldBeSpelledSetUp,
    pub _of: PhantomData<T>,
}

pub static SPAN_TEST_U8_VTABLE: rt::Const<(rt::VTable<SpanTestVtable<u8>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SpanTestVtable::<u8> {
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
        _of: PhantomData,
    },
},));

pub static SPAN_TEST_U16_VTABLE: rt::Const<(rt::VTable<SpanTestVtable<u16>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SpanTestVtable::<u16> {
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
        _of: PhantomData,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpanTestEmptyTest<gtest_TypeParam_> {
    pub base: SpanTest<gtest_TypeParam_>,
    pub _of: PhantomData<gtest_TypeParam_>,
}

rt::derives!([gtest_TypeParam_: Copy] SpanTestEmptyTest<gtest_TypeParam_>, base: SpanTest<gtest_TypeParam_>);

impl SpanTestEmptyTest<u8> {
    #[inline]
    pub unsafe fn construct(&self) {
        SpanTest::<u8>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SPAN_TEST_EMPTY_TEST_U8_VTABLE));
    }
}

impl<gtest_TypeParam_: Copy> SpanTestEmptyTest<gtest_TypeParam_> {
    pub unsafe fn test_body(&self) {
        let empty = span::<gtest_TypeParam_>::new();
        expect_true!(empty.empty(), c"../../third_party/inspector_protocol/crdtp/span_test.cc", c"empty.empty()", 23);
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut empty.size()),
            u32,
            usize,
            c"0u",
            c"empty.size()",
            c"../../third_party/inspector_protocol/crdtp/span_test.cc",
            24
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut empty.size_bytes()),
            u32,
            usize,
            c"0u",
            c"empty.size_bytes()",
            c"../../third_party/inspector_protocol/crdtp/span_test.cc",
            25
        );
        expect_eq_2!(
            Ptr::to(&mut empty.begin()),
            Ptr::to(&mut empty.end()),
            __wrap_iter<Ptr<gtest_TypeParam_>>,
            __wrap_iter<Ptr<gtest_TypeParam_>>,
            c"empty.begin()",
            c"empty.end()",
            c"../../third_party/inspector_protocol/crdtp/span_test.cc",
            26
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { SpanTest::<gtest_TypeParam_>::destroy(self); }
}

impl SpanTestEmptyTest<u16> {
    #[inline]
    pub unsafe fn construct(&self) {
        SpanTest::<u16>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SPAN_TEST_EMPTY_TEST_U16_VTABLE));
    }
}

pub static GTEST_SPAN_TEST_EMPTY_REGISTERED: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_gtest_span_test_empty_registered() {
    *GTEST_SPAN_TEST_EMPTY_REGISTERED.p().m() = {
        let a = Ptr::new(rt::EMPTY.as_ptr());
        rt::scoped!(
            string,
            t = string::with_value(
                c"../../third_party/inspector_protocol/crdtp/span_test.cc".p(),
                rt::zeroed!(allocator<i8>)
            )
        );
        rt::scoped!(CodeLocation, t_2 = CodeLocation::new(t.p(), 21));
        rt::object!(vector<string, allocator<string>>, t_3 = generate_names::<u8, u16>());
        TypeParameterizedTest::<Types<u8, u16>>::register_str::<SpanTestEmptyTest<u8>, SpanTestEmptyTest<u16>>(
            a,
            t_2.p(),
            c"SpanTest".p(),
            c"Empty".p(),
            0,
            t_3,
        )
    };
}

rt::forward!(SpanTestEmptyTest<u8> as Construct_27: construct(&self) = Self::construct);
rt::forward!(SpanTestEmptyTest<u16> as Construct_27: construct(&self) = Self::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpanTestEmptyTestVtable<gtest_TypeParam_> {
    pub destroy: unsafe fn(*mut SpanTestEmptyTest<gtest_TypeParam_>),
    pub delete: unsafe fn(*mut SpanTestEmptyTest<gtest_TypeParam_>),
    pub set_up: unsafe fn(*mut SpanTestEmptyTest<gtest_TypeParam_>),
    pub tear_down: unsafe fn(*mut SpanTestEmptyTest<gtest_TypeParam_>),
    pub test_body: unsafe fn(*mut SpanTestEmptyTest<gtest_TypeParam_>),
    pub setup: unsafe fn(*mut SpanTestEmptyTest<gtest_TypeParam_>) -> *mut TestSetupShouldBeSpelledSetUp,
    pub _of: PhantomData<gtest_TypeParam_>,
}

pub static SPAN_TEST_EMPTY_TEST_U8_VTABLE: rt::Const<(rt::VTable<SpanTestEmptyTestVtable<u8>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SpanTestEmptyTestVtable::<u8> {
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
            _of: PhantomData,
        },
    },));

pub static SPAN_TEST_EMPTY_TEST_U16_VTABLE: rt::Const<(rt::VTable<SpanTestEmptyTestVtable<u16>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SpanTestEmptyTestVtable::<u16> {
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
            _of: PhantomData,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpanTestSingleItemTest<gtest_TypeParam_> {
    pub base: SpanTest<gtest_TypeParam_>,
    pub _of: PhantomData<gtest_TypeParam_>,
}

rt::derives!([gtest_TypeParam_: Copy] SpanTestSingleItemTest<gtest_TypeParam_>, base: SpanTest<gtest_TypeParam_>);

impl SpanTestSingleItemTest<u8> {
    #[inline]
    pub unsafe fn construct(&self) {
        SpanTest::<u8>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SPAN_TEST_SINGLE_ITEM_TEST_U8_VTABLE));
    }

    pub unsafe fn test_body(&self) {
        let mut single_item: u8 = 42;
        let singular = span::with_first(single_item.p(), 1);
        expect_false!(
            singular.empty(),
            c"../../third_party/inspector_protocol/crdtp/span_test.cc",
            c"singular.empty()",
            32
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut singular.size()),
            u32,
            usize,
            c"1u",
            c"singular.size()",
            c"../../third_party/inspector_protocol/crdtp/span_test.cc",
            33
        );
        expect_eq!(
            Ptr::to(&mut size_of::<u8>()),
            Ptr::to(&mut singular.size_bytes()),
            usize,
            usize,
            c"sizeof(TypeParam)",
            c"singular.size_bytes()",
            c"../../third_party/inspector_protocol/crdtp/span_test.cc",
            34
        );
        expect_eq!(
            Ptr::to(&mut singular.begin().add(1)),
            Ptr::to(&mut singular.end()),
            __wrap_iter<Ptr<u8>>,
            __wrap_iter<Ptr<u8>>,
            c"singular.begin() + 1",
            c"singular.end()",
            c"../../third_party/inspector_protocol/crdtp/span_test.cc",
            35
        );
        expect_eq_2!(
            Ptr::to(&mut 42),
            singular.index(0),
            i32,
            u8,
            c"42",
            c"singular[0]",
            c"../../third_party/inspector_protocol/crdtp/span_test.cc",
            36
        );
    }
}

impl<gtest_TypeParam_: Copy> SpanTestSingleItemTest<gtest_TypeParam_> {
    #[inline]
    pub unsafe fn destroy(&self) { SpanTest::<gtest_TypeParam_>::destroy(self); }
}

impl SpanTestSingleItemTest<u16> {
    #[inline]
    pub unsafe fn construct(&self) {
        SpanTest::<u16>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SPAN_TEST_SINGLE_ITEM_TEST_U16_VTABLE));
    }

    pub unsafe fn test_body(&self) {
        let mut single_item: u16 = 42;
        let singular = span::with_first(single_item.p(), 1);
        expect_false!(
            singular.empty(),
            c"../../third_party/inspector_protocol/crdtp/span_test.cc",
            c"singular.empty()",
            32
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut singular.size()),
            u32,
            usize,
            c"1u",
            c"singular.size()",
            c"../../third_party/inspector_protocol/crdtp/span_test.cc",
            33
        );
        expect_eq!(
            Ptr::to(&mut size_of::<u16>()),
            Ptr::to(&mut singular.size_bytes()),
            usize,
            usize,
            c"sizeof(TypeParam)",
            c"singular.size_bytes()",
            c"../../third_party/inspector_protocol/crdtp/span_test.cc",
            34
        );
        expect_eq!(
            Ptr::to(&mut singular.begin().add(1)),
            Ptr::to(&mut singular.end()),
            __wrap_iter<Ptr<u16>>,
            __wrap_iter<Ptr<u16>>,
            c"singular.begin() + 1",
            c"singular.end()",
            c"../../third_party/inspector_protocol/crdtp/span_test.cc",
            35
        );
        expect_eq_2!(
            Ptr::to(&mut 42),
            singular.index(0),
            i32,
            u16,
            c"42",
            c"singular[0]",
            c"../../third_party/inspector_protocol/crdtp/span_test.cc",
            36
        );
    }
}

pub static GTEST_SPAN_TEST_SINGLE_ITEM_REGISTERED: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_gtest_span_test_single_item_registered() {
    *GTEST_SPAN_TEST_SINGLE_ITEM_REGISTERED.p().m() =
        {
            let a = Ptr::new(rt::EMPTY.as_ptr());
            rt::scoped!(
                string,
                t = string::with_value(
                    c"../../third_party/inspector_protocol/crdtp/span_test.cc".p(),
                    rt::zeroed!(allocator<i8>)
                )
            );
            rt::scoped!(CodeLocation, t_2 = CodeLocation::new(t.p(), 29));
            rt::object!(vector<string, allocator<string>>, t_3 = generate_names::<u8, u16>());
            TypeParameterizedTest::<Types<u8, u16>>::register_str::<
                SpanTestSingleItemTest<u8>,
                SpanTestSingleItemTest<u16>,
            >(a, t_2.p(), c"SpanTest".p(), c"SingleItem".p(), 0, t_3)
        };
}

rt::forward!(SpanTestSingleItemTest<u8> as Construct_29: construct(&self) = Self::construct);
rt::forward!(SpanTestSingleItemTest<u16> as Construct_29: construct(&self) = Self::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpanTestSingleItemTestVtable<gtest_TypeParam_> {
    pub destroy: unsafe fn(*mut SpanTestSingleItemTest<gtest_TypeParam_>),
    pub delete: unsafe fn(*mut SpanTestSingleItemTest<gtest_TypeParam_>),
    pub set_up: unsafe fn(*mut SpanTestSingleItemTest<gtest_TypeParam_>),
    pub tear_down: unsafe fn(*mut SpanTestSingleItemTest<gtest_TypeParam_>),
    pub test_body: unsafe fn(*mut SpanTestSingleItemTest<gtest_TypeParam_>),
    pub setup: unsafe fn(*mut SpanTestSingleItemTest<gtest_TypeParam_>) -> *mut TestSetupShouldBeSpelledSetUp,
    pub _of: PhantomData<gtest_TypeParam_>,
}

pub static SPAN_TEST_SINGLE_ITEM_TEST_U8_VTABLE: rt::Const<(rt::VTable<SpanTestSingleItemTestVtable<u8>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SpanTestSingleItemTestVtable::<u8> {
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
            _of: PhantomData,
        },
    },));

pub static SPAN_TEST_SINGLE_ITEM_TEST_U16_VTABLE: rt::Const<(rt::VTable<SpanTestSingleItemTestVtable<u16>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SpanTestSingleItemTestVtable::<u16> {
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
            _of: PhantomData,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpanTestFiveItemsTest<gtest_TypeParam_> {
    pub base: SpanTest<gtest_TypeParam_>,
    pub _of: PhantomData<gtest_TypeParam_>,
}

rt::derives!([gtest_TypeParam_: Copy] SpanTestFiveItemsTest<gtest_TypeParam_>, base: SpanTest<gtest_TypeParam_>);

impl SpanTestFiveItemsTest<u8> {
    #[inline]
    pub unsafe fn construct(&self) {
        SpanTest::<u8>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SPAN_TEST_FIVE_ITEMS_TEST_U8_VTABLE));
    }

    pub unsafe fn test_body(&self) {
        rt::scoped!(vector<u8, allocator<u8>>, test_input = vector::from_initializer_list(initializer_list::<u8>::of(&[31, 32, 33, 34, 35])));
        let five_items = span::with_first(test_input.data_mut(), 5);
        expect_false!(
            five_items.empty(),
            c"../../third_party/inspector_protocol/crdtp/span_test.cc",
            c"five_items.empty()",
            42
        );
        expect_eq!(
            Ptr::to(&mut 5),
            Ptr::to(&mut five_items.size()),
            u32,
            usize,
            c"5u",
            c"five_items.size()",
            c"../../third_party/inspector_protocol/crdtp/span_test.cc",
            43
        );
        expect_eq!(
            Ptr::to(&mut (size_of::<u8>() * 5)),
            Ptr::to(&mut five_items.size_bytes()),
            usize,
            usize,
            c"sizeof(TypeParam) * 5",
            c"five_items.size_bytes()",
            c"../../third_party/inspector_protocol/crdtp/span_test.cc",
            44
        );
        expect_eq!(
            Ptr::to(&mut five_items.begin().add(5)),
            Ptr::to(&mut five_items.end()),
            __wrap_iter<Ptr<u8>>,
            __wrap_iter<Ptr<u8>>,
            c"five_items.begin() + 5",
            c"five_items.end()",
            c"../../third_party/inspector_protocol/crdtp/span_test.cc",
            45
        );
        expect_eq!(
            Ptr::to(&mut 31),
            five_items.index(0),
            i32,
            u8,
            c"31",
            c"five_items[0]",
            c"../../third_party/inspector_protocol/crdtp/span_test.cc",
            46
        );
        expect_eq!(
            Ptr::to(&mut 32),
            five_items.index(1),
            i32,
            u8,
            c"32",
            c"five_items[1]",
            c"../../third_party/inspector_protocol/crdtp/span_test.cc",
            47
        );
        expect_eq!(
            Ptr::to(&mut 33),
            five_items.index(2),
            i32,
            u8,
            c"33",
            c"five_items[2]",
            c"../../third_party/inspector_protocol/crdtp/span_test.cc",
            48
        );
        expect_eq!(
            Ptr::to(&mut 34),
            five_items.index(3),
            i32,
            u8,
            c"34",
            c"five_items[3]",
            c"../../third_party/inspector_protocol/crdtp/span_test.cc",
            49
        );
        expect_eq!(
            Ptr::to(&mut 35),
            five_items.index(4),
            i32,
            u8,
            c"35",
            c"five_items[4]",
            c"../../third_party/inspector_protocol/crdtp/span_test.cc",
            50
        );
        let three_items = five_items.subspan(2, DYNAMIC_EXTENT);
        expect_eq!(
            Ptr::to(&mut 3),
            Ptr::to(&mut three_items.size()),
            u32,
            usize,
            c"3u",
            c"three_items.size()",
            c"../../third_party/inspector_protocol/crdtp/span_test.cc",
            52
        );
        expect_eq!(
            Ptr::to(&mut 33),
            three_items.index(0),
            i32,
            u8,
            c"33",
            c"three_items[0]",
            c"../../third_party/inspector_protocol/crdtp/span_test.cc",
            53
        );
        expect_eq!(
            Ptr::to(&mut 34),
            three_items.index(1),
            i32,
            u8,
            c"34",
            c"three_items[1]",
            c"../../third_party/inspector_protocol/crdtp/span_test.cc",
            54
        );
        expect_eq!(
            Ptr::to(&mut 35),
            three_items.index(2),
            i32,
            u8,
            c"35",
            c"three_items[2]",
            c"../../third_party/inspector_protocol/crdtp/span_test.cc",
            55
        );
        let two_items = five_items.subspan(2, 2);
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut two_items.size()),
            u32,
            usize,
            c"2u",
            c"two_items.size()",
            c"../../third_party/inspector_protocol/crdtp/span_test.cc",
            57
        );
        expect_eq!(
            Ptr::to(&mut 33),
            two_items.index(0),
            i32,
            u8,
            c"33",
            c"two_items[0]",
            c"../../third_party/inspector_protocol/crdtp/span_test.cc",
            58
        );
        expect_eq_2!(
            Ptr::to(&mut 34),
            two_items.index(1),
            i32,
            u8,
            c"34",
            c"two_items[1]",
            c"../../third_party/inspector_protocol/crdtp/span_test.cc",
            59
        );
    }
}

impl<gtest_TypeParam_: Copy> SpanTestFiveItemsTest<gtest_TypeParam_> {
    #[inline]
    pub unsafe fn destroy(&self) { SpanTest::<gtest_TypeParam_>::destroy(self); }
}

impl SpanTestFiveItemsTest<u16> {
    #[inline]
    pub unsafe fn construct(&self) {
        SpanTest::<u16>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SPAN_TEST_FIVE_ITEMS_TEST_U16_VTABLE));
    }

    pub unsafe fn test_body(&self) {
        rt::scoped!(vector<u16, allocator<u16>>, test_input = vector::from_initializer_list(initializer_list::<u16>::of(&[31, 32, 33, 34, 35])));
        let five_items = span::with_first(test_input.data_mut(), 5);
        expect_false!(
            five_items.empty(),
            c"../../third_party/inspector_protocol/crdtp/span_test.cc",
            c"five_items.empty()",
            42
        );
        expect_eq!(
            Ptr::to(&mut 5),
            Ptr::to(&mut five_items.size()),
            u32,
            usize,
            c"5u",
            c"five_items.size()",
            c"../../third_party/inspector_protocol/crdtp/span_test.cc",
            43
        );
        expect_eq!(
            Ptr::to(&mut (size_of::<u16>() * 5)),
            Ptr::to(&mut five_items.size_bytes()),
            usize,
            usize,
            c"sizeof(TypeParam) * 5",
            c"five_items.size_bytes()",
            c"../../third_party/inspector_protocol/crdtp/span_test.cc",
            44
        );
        expect_eq!(
            Ptr::to(&mut five_items.begin().add(5)),
            Ptr::to(&mut five_items.end()),
            __wrap_iter<Ptr<u16>>,
            __wrap_iter<Ptr<u16>>,
            c"five_items.begin() + 5",
            c"five_items.end()",
            c"../../third_party/inspector_protocol/crdtp/span_test.cc",
            45
        );
        expect_eq!(
            Ptr::to(&mut 31),
            five_items.index(0),
            i32,
            u16,
            c"31",
            c"five_items[0]",
            c"../../third_party/inspector_protocol/crdtp/span_test.cc",
            46
        );
        expect_eq!(
            Ptr::to(&mut 32),
            five_items.index(1),
            i32,
            u16,
            c"32",
            c"five_items[1]",
            c"../../third_party/inspector_protocol/crdtp/span_test.cc",
            47
        );
        expect_eq!(
            Ptr::to(&mut 33),
            five_items.index(2),
            i32,
            u16,
            c"33",
            c"five_items[2]",
            c"../../third_party/inspector_protocol/crdtp/span_test.cc",
            48
        );
        expect_eq!(
            Ptr::to(&mut 34),
            five_items.index(3),
            i32,
            u16,
            c"34",
            c"five_items[3]",
            c"../../third_party/inspector_protocol/crdtp/span_test.cc",
            49
        );
        expect_eq!(
            Ptr::to(&mut 35),
            five_items.index(4),
            i32,
            u16,
            c"35",
            c"five_items[4]",
            c"../../third_party/inspector_protocol/crdtp/span_test.cc",
            50
        );
        let three_items = five_items.subspan(2, DYNAMIC_EXTENT);
        expect_eq!(
            Ptr::to(&mut 3),
            Ptr::to(&mut three_items.size()),
            u32,
            usize,
            c"3u",
            c"three_items.size()",
            c"../../third_party/inspector_protocol/crdtp/span_test.cc",
            52
        );
        expect_eq!(
            Ptr::to(&mut 33),
            three_items.index(0),
            i32,
            u16,
            c"33",
            c"three_items[0]",
            c"../../third_party/inspector_protocol/crdtp/span_test.cc",
            53
        );
        expect_eq!(
            Ptr::to(&mut 34),
            three_items.index(1),
            i32,
            u16,
            c"34",
            c"three_items[1]",
            c"../../third_party/inspector_protocol/crdtp/span_test.cc",
            54
        );
        expect_eq!(
            Ptr::to(&mut 35),
            three_items.index(2),
            i32,
            u16,
            c"35",
            c"three_items[2]",
            c"../../third_party/inspector_protocol/crdtp/span_test.cc",
            55
        );
        let two_items = five_items.subspan(2, 2);
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut two_items.size()),
            u32,
            usize,
            c"2u",
            c"two_items.size()",
            c"../../third_party/inspector_protocol/crdtp/span_test.cc",
            57
        );
        expect_eq!(
            Ptr::to(&mut 33),
            two_items.index(0),
            i32,
            u16,
            c"33",
            c"two_items[0]",
            c"../../third_party/inspector_protocol/crdtp/span_test.cc",
            58
        );
        expect_eq_2!(
            Ptr::to(&mut 34),
            two_items.index(1),
            i32,
            u16,
            c"34",
            c"two_items[1]",
            c"../../third_party/inspector_protocol/crdtp/span_test.cc",
            59
        );
    }
}

pub static GTEST_SPAN_TEST_FIVE_ITEMS_REGISTERED: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_gtest_span_test_five_items_registered() {
    *GTEST_SPAN_TEST_FIVE_ITEMS_REGISTERED.p().m() = {
        let a = Ptr::new(rt::EMPTY.as_ptr());
        rt::scoped!(
            string,
            t = string::with_value(
                c"../../third_party/inspector_protocol/crdtp/span_test.cc".p(),
                rt::zeroed!(allocator<i8>)
            )
        );
        rt::scoped!(CodeLocation, t_2 = CodeLocation::new(t.p(), 39));
        rt::object!(vector<string, allocator<string>>, t_3 = generate_names::<u8, u16>());
        TypeParameterizedTest::<Types<u8, u16>>::register_str::<SpanTestFiveItemsTest<u8>, SpanTestFiveItemsTest<u16>>(
            a,
            t_2.p(),
            c"SpanTest".p(),
            c"FiveItems".p(),
            0,
            t_3,
        )
    };
}

rt::forward!(SpanTestFiveItemsTest<u8> as Construct_28: construct(&self) = Self::construct);
rt::forward!(SpanTestFiveItemsTest<u16> as Construct_28: construct(&self) = Self::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpanTestFiveItemsTestVtable<gtest_TypeParam_> {
    pub destroy: unsafe fn(*mut SpanTestFiveItemsTest<gtest_TypeParam_>),
    pub delete: unsafe fn(*mut SpanTestFiveItemsTest<gtest_TypeParam_>),
    pub set_up: unsafe fn(*mut SpanTestFiveItemsTest<gtest_TypeParam_>),
    pub tear_down: unsafe fn(*mut SpanTestFiveItemsTest<gtest_TypeParam_>),
    pub test_body: unsafe fn(*mut SpanTestFiveItemsTest<gtest_TypeParam_>),
    pub setup: unsafe fn(*mut SpanTestFiveItemsTest<gtest_TypeParam_>) -> *mut TestSetupShouldBeSpelledSetUp,
    pub _of: PhantomData<gtest_TypeParam_>,
}

pub static SPAN_TEST_FIVE_ITEMS_TEST_U8_VTABLE: rt::Const<(rt::VTable<SpanTestFiveItemsTestVtable<u8>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SpanTestFiveItemsTestVtable::<u8> {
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
            _of: PhantomData,
        },
    },));

pub static SPAN_TEST_FIVE_ITEMS_TEST_U16_VTABLE: rt::Const<(rt::VTable<SpanTestFiveItemsTestVtable<u16>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SpanTestFiveItemsTestVtable::<u16> {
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
            _of: PhantomData,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpanFromTestFromConstCharAndLiteralTest {
    pub base: Test,
}

rt::derives!(SpanFromTestFromConstCharAndLiteralTest, base: Test);

impl SpanFromTestFromConstCharAndLiteralTest {
    pub unsafe fn test_body(&self) {
        // Testing this is useful because strlen(nullptr) is undefined.
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptrrtcvoid_u8_const(c"nullptr".p(), c"SpanFrom(nullptr).data()".p(), Ptr::null(), span_from(Ptr::null()).data()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".p(),
                        64,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut span_from(Ptr::null()).size()),
            u32,
            usize,
            c"0u",
            c"SpanFrom(nullptr).size()",
            c"../../third_party/inspector_protocol/crdtp/span_test.cc",
            65
        );
        let empty = Ptr::new(rt::EMPTY.as_ptr());
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_3::<FormatForComparisonPtr<Ptr<i8>>>(c"kEmpty".p(), c"reinterpret_cast<const char*>(SpanFrom(kEmpty).data())".p(), empty.p(), Ptr::to(&mut span_from(empty).data().cast())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".p(),
                        68,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut span_from(empty).size()),
            u32,
            usize,
            c"0u",
            c"SpanFrom(kEmpty).size()",
            c"../../third_party/inspector_protocol/crdtp/span_test.cc",
            69
        );
        let foo = c"foo".p();
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_3::<FormatForComparisonPtr<Ptr<i8>>>(c"kFoo".p(), c"reinterpret_cast<const char*>(SpanFrom(kFoo).data())".p(), foo.p(), Ptr::to(&mut span_from(foo).data().cast())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/span_test.cc".p(),
                        72,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            Ptr::to(&mut 3),
            Ptr::to(&mut span_from(foo).size()),
            u32,
            usize,
            c"3u",
            c"SpanFrom(kFoo).size()",
            c"../../third_party/inspector_protocol/crdtp/span_test.cc",
            73
        );
        expect_eq_2!(
            Ptr::to(&mut 3),
            Ptr::to(&mut span_from(c"foo".p()).size()),
            u32,
            usize,
            c"3u",
            c"SpanFrom(\"foo\").size()",
            c"../../third_party/inspector_protocol/crdtp/span_test.cc",
            75
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SpanFromTest".p(), rt::zeroed!(allocator<i8>))).0), c"FromConstCharAndLiteral".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/span_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 62)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/span_test.cc".p(), 62), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/span_test.cc".p(), 62), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSpanFromTestFromConstCharAndLiteralTest>(TestFactoryImpl::<SpanFromTestFromConstCharAndLiteralTest>::new_span_from_test_from_const_char_and_literal_test())).0).release().cast())
    };
}

impl SpanFromTestFromConstCharAndLiteralTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SPAN_FROM_TEST_FROM_CONST_CHAR_AND_LITERAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpanFromTestFromConstCharAndLiteralTestVtable {
    pub destroy: unsafe fn(*mut SpanFromTestFromConstCharAndLiteralTest),
    pub delete: unsafe fn(*mut SpanFromTestFromConstCharAndLiteralTest),
    pub set_up: unsafe fn(*mut SpanFromTestFromConstCharAndLiteralTest),
    pub tear_down: unsafe fn(*mut SpanFromTestFromConstCharAndLiteralTest),
    pub test_body: unsafe fn(*mut SpanFromTestFromConstCharAndLiteralTest),
    pub setup: unsafe fn(*mut SpanFromTestFromConstCharAndLiteralTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SPAN_FROM_TEST_FROM_CONST_CHAR_AND_LITERAL_TEST_VTABLE: rt::Const<(
    rt::VTable<SpanFromTestFromConstCharAndLiteralTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SpanFromTestFromConstCharAndLiteralTestVtable {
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
pub struct SpanFromTestFromVectorUint8AndUint16Test {
    pub base: Test,
}

rt::derives!(SpanFromTestFromVectorUint8AndUint16Test, base: Test);

impl SpanFromTestFromVectorUint8AndUint16Test {
    pub unsafe fn test_body(&self) {
        rt::scoped!(vector<u8, allocator<u8>>, foo = vector::from_initializer_list(initializer_list::<u8>::of(&[b'f', b'o', b'o'])));
        let foo_span = span_from_vector(foo.p());
        expect_eq!(
            Ptr::to(&mut foo.size()),
            Ptr::to(&mut foo_span.size()),
            usize,
            usize,
            c"foo.size()",
            c"foo_span.size()",
            c"../../third_party/inspector_protocol/crdtp/span_test.cc",
            81
        );
        rt::scoped!(vector<u16, allocator<u16>>, bar = vector::from_initializer_list(initializer_list::<u16>::of(&[0xff, 0xef, 0xeb])));
        let bar_span = span_from_vector(bar.p());
        expect_eq_2!(
            Ptr::to(&mut bar.size()),
            Ptr::to(&mut bar_span.size()),
            usize,
            usize,
            c"bar.size()",
            c"bar_span.size()",
            c"../../third_party/inspector_protocol/crdtp/span_test.cc",
            85
        );
    }
}

pub static SPAN_FROM_TEST_FROM_VECTOR_UINT8_AND_UINT16_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_span_from_test_from_vector_uint8_and_uint16_test_test_info() {
    *SPAN_FROM_TEST_FROM_VECTOR_UINT8_AND_UINT16_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SpanFromTest".p(), rt::zeroed!(allocator<i8>))).0), c"FromVectorUint8AndUint16".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/span_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 78)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/span_test.cc".p(), 78), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/span_test.cc".p(), 78), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSpanFromTestFromVectorUint8AndUint16Test>(TestFactoryImpl::<SpanFromTestFromVectorUint8AndUint16Test>::new_span_from_test_from_vector_uint8_and_uint16_test())).0).release().cast())
    };
}

impl SpanFromTestFromVectorUint8AndUint16Test {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SPAN_FROM_TEST_FROM_VECTOR_UINT8_AND_UINT16_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpanFromTestFromVectorUint8AndUint16TestVtable {
    pub destroy: unsafe fn(*mut SpanFromTestFromVectorUint8AndUint16Test),
    pub delete: unsafe fn(*mut SpanFromTestFromVectorUint8AndUint16Test),
    pub set_up: unsafe fn(*mut SpanFromTestFromVectorUint8AndUint16Test),
    pub tear_down: unsafe fn(*mut SpanFromTestFromVectorUint8AndUint16Test),
    pub test_body: unsafe fn(*mut SpanFromTestFromVectorUint8AndUint16Test),
    pub setup: unsafe fn(*mut SpanFromTestFromVectorUint8AndUint16Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SPAN_FROM_TEST_FROM_VECTOR_UINT8_AND_UINT16_TEST_VTABLE: rt::Const<(
    rt::VTable<SpanFromTestFromVectorUint8AndUint16TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SpanFromTestFromVectorUint8AndUint16TestVtable {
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
pub struct SpanFromTestFromVectorImplicitTest {
    pub base: Test,
}

rt::derives!(SpanFromTestFromVectorImplicitTest, base: Test);

impl SpanFromTestFromVectorImplicitTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(vector<u8, allocator<u8>>, foo = vector::from_initializer_list(initializer_list::<u8>::of(&[b'f', b'o', b'o'])));
        let foo_span = span::from_value_vector_ref(foo.p());
        expect_eq_2!(
            Ptr::to(&mut foo.size()),
            Ptr::to(&mut foo_span.size()),
            usize,
            usize,
            c"foo.size()",
            c"foo_span.size()",
            c"../../third_party/inspector_protocol/crdtp/span_test.cc",
            91
        );
    }
}

pub static SPAN_FROM_TEST_FROM_VECTOR_IMPLICIT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_span_from_test_from_vector_implicit_test_test_info() {
    *SPAN_FROM_TEST_FROM_VECTOR_IMPLICIT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SpanFromTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"FromVectorImplicit".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../third_party/inspector_protocol/crdtp/span_test.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    88,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/span_test.cc".p(),
                88,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/span_test.cc".p(),
                88,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSpanFromTestFromVectorImplicitTest>(
                    TestFactoryImpl::<SpanFromTestFromVectorImplicitTest>::new_span_from_test_from_vector_implicit_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl SpanFromTestFromVectorImplicitTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SPAN_FROM_TEST_FROM_VECTOR_IMPLICIT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpanFromTestFromVectorImplicitTestVtable {
    pub destroy: unsafe fn(*mut SpanFromTestFromVectorImplicitTest),
    pub delete: unsafe fn(*mut SpanFromTestFromVectorImplicitTest),
    pub set_up: unsafe fn(*mut SpanFromTestFromVectorImplicitTest),
    pub tear_down: unsafe fn(*mut SpanFromTestFromVectorImplicitTest),
    pub test_body: unsafe fn(*mut SpanFromTestFromVectorImplicitTest),
    pub setup: unsafe fn(*mut SpanFromTestFromVectorImplicitTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SPAN_FROM_TEST_FROM_VECTOR_IMPLICIT_TEST_VTABLE: rt::Const<(
    rt::VTable<SpanFromTestFromVectorImplicitTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SpanFromTestFromVectorImplicitTestVtable {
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
pub struct SpanComparisonsByteWiseLexicographicalOrderTest {
    pub base: Test,
}

rt::derives!(SpanComparisonsByteWiseLexicographicalOrderTest, base: Test);

impl SpanComparisonsByteWiseLexicographicalOrderTest {
    pub unsafe fn test_body(&self) {
        // Compare the empty span.
        expect_false!(
            span_less_than(span::new(), span::new()),
            c"../../third_party/inspector_protocol/crdtp/span_test.cc",
            c"SpanLessThan(span<uint8_t>(), span<uint8_t>())",
            96
        );
        expect_true!(
            span_equals(span::new(), span::new()),
            c"../../third_party/inspector_protocol/crdtp/span_test.cc",
            c"SpanEquals(span<uint8_t>(), span<uint8_t>())",
            97
        );
        // Compare message with itself.
        rt::scoped!(string, msg = string::with_value(c"Hello, world".p(), rt::zeroed!(allocator<i8>)));
        expect_false!(
            span_less_than(span_from_string(msg.p()), span_from_string(msg.p())),
            c"../../third_party/inspector_protocol/crdtp/span_test.cc",
            c"SpanLessThan(SpanFrom(msg), SpanFrom(msg))",
            101
        );
        expect_true!(
            span_equals(span_from_string(msg.p()), span_from_string(msg.p())),
            c"../../third_party/inspector_protocol/crdtp/span_test.cc",
            c"SpanEquals(SpanFrom(msg), SpanFrom(msg))",
            102
        );
        // Compare message and copy.
        expect_false!(
            span_less_than(
                span_from_string(msg.p()),
                span_from_string(Ptr::to(&mut rt::scoped(string::new_copy(msg.p())).0))
            ),
            c"../../third_party/inspector_protocol/crdtp/span_test.cc",
            c"SpanLessThan(SpanFrom(msg), SpanFrom(std::string(msg)))",
            105
        );
        expect_true!(
            span_equals(
                span_from_string(msg.p()),
                span_from_string(Ptr::to(&mut rt::scoped(string::new_copy(msg.p())).0))
            ),
            c"../../third_party/inspector_protocol/crdtp/span_test.cc",
            c"SpanEquals(SpanFrom(msg), SpanFrom(std::string(msg)))",
            106
        );
        // Compare two messages. |lesser_msg| < |msg| because of the first
        // byte ('A' < 'H').
        rt::scoped!(string, lesser_msg = string::with_value(c"A lesser message.".p(), rt::zeroed!(allocator<i8>)));
        expect_true!(
            span_less_than(span_from_string(lesser_msg.p()), span_from_string(msg.p())),
            c"../../third_party/inspector_protocol/crdtp/span_test.cc",
            c"SpanLessThan(SpanFrom(lesser_msg), SpanFrom(msg))",
            111
        );
        expect_false!(
            span_less_than(span_from_string(msg.p()), span_from_string(lesser_msg.p())),
            c"../../third_party/inspector_protocol/crdtp/span_test.cc",
            c"SpanLessThan(SpanFrom(msg), SpanFrom(lesser_msg))",
            112
        );
        expect_false_2!(
            span_equals(span_from_string(msg.p()), span_from_string(lesser_msg.p())),
            c"../../third_party/inspector_protocol/crdtp/span_test.cc",
            c"SpanEquals(SpanFrom(msg), SpanFrom(lesser_msg))",
            113
        );
    }
}

pub static SPAN_COMPARISONS_BYTE_WISE_LEXICOGRAPHICAL_ORDER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_span_comparisons_byte_wise_lexicographical_order_test_test_info() {
    *SPAN_COMPARISONS_BYTE_WISE_LEXICOGRAPHICAL_ORDER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SpanComparisons".p(), rt::zeroed!(allocator<i8>))).0), c"ByteWiseLexicographicalOrder".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/span_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 94)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/span_test.cc".p(), 94), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/span_test.cc".p(), 94), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSpanComparisonsByteWiseLexicographicalOrderTest>(TestFactoryImpl::<SpanComparisonsByteWiseLexicographicalOrderTest>::new_span_comparisons_byte_wise_lexicographical_order_test())).0).release().cast())
    };
}

impl SpanComparisonsByteWiseLexicographicalOrderTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SPAN_COMPARISONS_BYTE_WISE_LEXICOGRAPHICAL_ORDER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpanComparisonsByteWiseLexicographicalOrderTestVtable {
    pub destroy: unsafe fn(*mut SpanComparisonsByteWiseLexicographicalOrderTest),
    pub delete: unsafe fn(*mut SpanComparisonsByteWiseLexicographicalOrderTest),
    pub set_up: unsafe fn(*mut SpanComparisonsByteWiseLexicographicalOrderTest),
    pub tear_down: unsafe fn(*mut SpanComparisonsByteWiseLexicographicalOrderTest),
    pub test_body: unsafe fn(*mut SpanComparisonsByteWiseLexicographicalOrderTest),
    pub setup: unsafe fn(*mut SpanComparisonsByteWiseLexicographicalOrderTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SPAN_COMPARISONS_BYTE_WISE_LEXICOGRAPHICAL_ORDER_TEST_VTABLE: rt::Const<(
    rt::VTable<SpanComparisonsByteWiseLexicographicalOrderTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SpanComparisonsByteWiseLexicographicalOrderTestVtable {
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
