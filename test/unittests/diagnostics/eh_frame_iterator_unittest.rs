// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/diagnostics/eh-frame-iterator-unittest.cc

use std::ptr;
use crate::lib::memory::{
    UniquePtrEhFrameIteratorTestSLEB128DecodingNegativeTest, UniquePtrEhFrameIteratorTestSLEB128DecodingPositiveTest,
    UniquePtrEhFrameIteratorTestSkipTest, UniquePtrEhFrameIteratorTestULEB128DecodingTest,
    UniquePtrEhFrameIteratorTestValuesTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::src::diagnostics::eh_frame::EhFrameIterator;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_eh_frame_iterator_test;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_3, expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameIteratorTest {
    pub base: Test,
}

rt::derives!(EhFrameIteratorTest, base: Test);

impl EhFrameIteratorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(EH_FRAME_ITERATOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameIteratorTestVtable {
    pub destroy: unsafe fn(*mut EhFrameIteratorTest),
    pub delete: unsafe fn(*mut EhFrameIteratorTest),
    pub set_up: unsafe fn(*mut EhFrameIteratorTest),
    pub tear_down: unsafe fn(*mut EhFrameIteratorTest),
    pub test_body: unsafe fn(*mut EhFrameIteratorTest),
    pub setup: unsafe fn(*mut EhFrameIteratorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static EH_FRAME_ITERATOR_TEST_VTABLE: rt::Const<(rt::VTable<EhFrameIteratorTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: EhFrameIteratorTestVtable {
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
pub struct EhFrameIteratorTestValuesTest {
    pub base: EhFrameIteratorTest,
}

rt::derives!(EhFrameIteratorTestValuesTest, base: EhFrameIteratorTest);

impl EhFrameIteratorTestValuesTest {
    pub unsafe fn test_body(&self) {
        // Assuming little endian.
        let iterator = EhFrameIterator::new(
            TEST_BODY_ENCODED.p()[0].p(),
            TEST_BODY_ENCODED.p()[0].p().add(rt::len(TEST_BODY_ENCODED.p())),
        );
        expect_eq_3!(
            Ptr::to(&mut 0xDEADC0DE),
            Ptr::to(&mut iterator.get_next_uint32()),
            c"0xDEADC0DE",
            c"iterator.GetNextUInt32()",
            c"../../test/unittests/diagnostics/eh-frame-iterator-unittest.cc",
            25
        );
        expect_eq!(
            Ptr::to(&mut 0xBEEF),
            Ptr::to(&mut iterator.get_next_uint16()),
            i32,
            u16,
            c"0xBEEF",
            c"iterator.GetNextUInt16()",
            c"../../test/unittests/diagnostics/eh-frame-iterator-unittest.cc",
            26
        );
        expect_eq!(
            Ptr::to(&mut 0xFF),
            Ptr::to(&mut iterator.get_next_byte()),
            i32,
            u8,
            c"0xFF",
            c"iterator.GetNextByte()",
            c"../../test/unittests/diagnostics/eh-frame-iterator-unittest.cc",
            27
        );
        expect_true_2!(
            iterator.done(),
            c"../../test/unittests/diagnostics/eh-frame-iterator-unittest.cc",
            c"iterator.Done()",
            28
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"EhFrameIteratorTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Values".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/diagnostics/eh-frame-iterator-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    21,
                ))
                .0,
            ),
            get_type_id_eh_frame_iterator_test(),
            SuiteApiResolver::<EhFrameIteratorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/diagnostics/eh-frame-iterator-unittest.cc".p(),
                21,
            ),
            SuiteApiResolver::<EhFrameIteratorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/diagnostics/eh-frame-iterator-unittest.cc".p(),
                21,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrEhFrameIteratorTestValuesTest>(
                    TestFactoryImpl::<EhFrameIteratorTestValuesTest>::new_eh_frame_iterator_test_values_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

/// Assuming little endian.
pub static TEST_BODY_ENCODED: rt::Const<[u8; 7]> = rt::Const::new([0xDE, 0xC0, 0xAD, 0xDE, 0xEF, 0xBE, 0xFF]);

impl EhFrameIteratorTestValuesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        EhFrameIteratorTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(EH_FRAME_ITERATOR_TEST_VALUES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { EhFrameIteratorTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameIteratorTestValuesTestVtable {
    pub destroy: unsafe fn(*mut EhFrameIteratorTestValuesTest),
    pub delete: unsafe fn(*mut EhFrameIteratorTestValuesTest),
    pub set_up: unsafe fn(*mut EhFrameIteratorTestValuesTest),
    pub tear_down: unsafe fn(*mut EhFrameIteratorTestValuesTest),
    pub test_body: unsafe fn(*mut EhFrameIteratorTestValuesTest),
    pub setup: unsafe fn(*mut EhFrameIteratorTestValuesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static EH_FRAME_ITERATOR_TEST_VALUES_TEST_VTABLE: rt::Const<(rt::VTable<EhFrameIteratorTestValuesTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: EhFrameIteratorTestValuesTestVtable {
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
pub struct EhFrameIteratorTestSkipTest {
    pub base: EhFrameIteratorTest,
}

rt::derives!(EhFrameIteratorTestSkipTest, base: EhFrameIteratorTest);

impl EhFrameIteratorTestSkipTest {
    pub unsafe fn test_body(&self) {
        let iterator = EhFrameIterator::new(
            EH_FRAME_ITERATOR_TEST_SKIP_TEST_TEST_BODY_ENCODED.p()[0].p(),
            EH_FRAME_ITERATOR_TEST_SKIP_TEST_TEST_BODY_ENCODED.p()[0]
                .p()
                .add(rt::len(EH_FRAME_ITERATOR_TEST_SKIP_TEST_TEST_BODY_ENCODED.p())),
        );
        iterator.skip(2);
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut iterator.get_current_offset()),
            i32,
            i32,
            c"2",
            c"iterator.GetCurrentOffset()",
            c"../../test/unittests/diagnostics/eh-frame-iterator-unittest.cc",
            35
        );
        expect_eq!(
            Ptr::to(&mut 0xC0),
            Ptr::to(&mut iterator.get_next_byte()),
            i32,
            u8,
            c"0xC0",
            c"iterator.GetNextByte()",
            c"../../test/unittests/diagnostics/eh-frame-iterator-unittest.cc",
            36
        );
        iterator.skip(1);
        expect_true_2!(
            iterator.done(),
            c"../../test/unittests/diagnostics/eh-frame-iterator-unittest.cc",
            c"iterator.Done()",
            38
        );
    }
}

pub static EH_FRAME_ITERATOR_TEST_SKIP_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_eh_frame_iterator_test_skip_test_test_info() {
    *EH_FRAME_ITERATOR_TEST_SKIP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"EhFrameIteratorTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Skip".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/diagnostics/eh-frame-iterator-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    31,
                ))
                .0,
            ),
            get_type_id_eh_frame_iterator_test(),
            SuiteApiResolver::<EhFrameIteratorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/diagnostics/eh-frame-iterator-unittest.cc".p(),
                31,
            ),
            SuiteApiResolver::<EhFrameIteratorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/diagnostics/eh-frame-iterator-unittest.cc".p(),
                31,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrEhFrameIteratorTestSkipTest>(
                    TestFactoryImpl::<EhFrameIteratorTestSkipTest>::new_eh_frame_iterator_test_skip_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

pub static EH_FRAME_ITERATOR_TEST_SKIP_TEST_TEST_BODY_ENCODED: rt::Const<[u8; 4]> =
    rt::Const::new([0xDE, 0xAD, 0xC0, 0xDE]);

impl EhFrameIteratorTestSkipTest {
    #[inline]
    pub unsafe fn construct(&self) {
        EhFrameIteratorTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(EH_FRAME_ITERATOR_TEST_SKIP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { EhFrameIteratorTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameIteratorTestSkipTestVtable {
    pub destroy: unsafe fn(*mut EhFrameIteratorTestSkipTest),
    pub delete: unsafe fn(*mut EhFrameIteratorTestSkipTest),
    pub set_up: unsafe fn(*mut EhFrameIteratorTestSkipTest),
    pub tear_down: unsafe fn(*mut EhFrameIteratorTestSkipTest),
    pub test_body: unsafe fn(*mut EhFrameIteratorTestSkipTest),
    pub setup: unsafe fn(*mut EhFrameIteratorTestSkipTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static EH_FRAME_ITERATOR_TEST_SKIP_TEST_VTABLE: rt::Const<(rt::VTable<EhFrameIteratorTestSkipTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: EhFrameIteratorTestSkipTestVtable {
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
pub struct EhFrameIteratorTestULEB128DecodingTest {
    pub base: EhFrameIteratorTest,
}

rt::derives!(EhFrameIteratorTestULEB128DecodingTest, base: EhFrameIteratorTest);

impl EhFrameIteratorTestULEB128DecodingTest {
    pub unsafe fn test_body(&self) {
        let iterator = EhFrameIterator::new(
            EH_FRAME_ITERATOR_TEST_ULEB128_DECODING_TEST_TEST_BODY_ENCODED.p()[0].p(),
            EH_FRAME_ITERATOR_TEST_ULEB128_DECODING_TEST_TEST_BODY_ENCODED.p()[0]
                .p()
                .add(rt::len(EH_FRAME_ITERATOR_TEST_ULEB128_DECODING_TEST_TEST_BODY_ENCODED.p())),
        );
        expect_eq_3!(
            Ptr::to(&mut 624485),
            Ptr::to(&mut iterator.get_next_u_leb128()),
            c"624485u",
            c"iterator.GetNextULeb128()",
            c"../../test/unittests/diagnostics/eh-frame-iterator-unittest.cc",
            44
        );
        expect_true_2!(
            iterator.done(),
            c"../../test/unittests/diagnostics/eh-frame-iterator-unittest.cc",
            c"iterator.Done()",
            45
        );
    }
}

pub static EH_FRAME_ITERATOR_TEST_ULEB128_DECODING_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_eh_frame_iterator_test_uleb128_decoding_test_test_info() {
    *EH_FRAME_ITERATOR_TEST_ULEB128_DECODING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"EhFrameIteratorTest".p(), rt::zeroed!(allocator<i8>))).0), c"ULEB128Decoding".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/diagnostics/eh-frame-iterator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 41)).0), get_type_id_eh_frame_iterator_test(), SuiteApiResolver::<EhFrameIteratorTest>::get_set_up_case_or_suite(c"../../test/unittests/diagnostics/eh-frame-iterator-unittest.cc".p(), 41), SuiteApiResolver::<EhFrameIteratorTest>::get_tear_down_case_or_suite(c"../../test/unittests/diagnostics/eh-frame-iterator-unittest.cc".p(), 41), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrEhFrameIteratorTestULEB128DecodingTest>(TestFactoryImpl::<EhFrameIteratorTestULEB128DecodingTest>::new_eh_frame_iterator_test_uleb128_decoding_test())).0).release().cast())
    };
}

pub static EH_FRAME_ITERATOR_TEST_ULEB128_DECODING_TEST_TEST_BODY_ENCODED: rt::Const<[u8; 3]> =
    rt::Const::new([0xE5, 0x8E, 0x26]);

impl EhFrameIteratorTestULEB128DecodingTest {
    #[inline]
    pub unsafe fn construct(&self) {
        EhFrameIteratorTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(EH_FRAME_ITERATOR_TEST_ULEB128_DECODING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { EhFrameIteratorTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameIteratorTestULEB128DecodingTestVtable {
    pub destroy: unsafe fn(*mut EhFrameIteratorTestULEB128DecodingTest),
    pub delete: unsafe fn(*mut EhFrameIteratorTestULEB128DecodingTest),
    pub set_up: unsafe fn(*mut EhFrameIteratorTestULEB128DecodingTest),
    pub tear_down: unsafe fn(*mut EhFrameIteratorTestULEB128DecodingTest),
    pub test_body: unsafe fn(*mut EhFrameIteratorTestULEB128DecodingTest),
    pub setup: unsafe fn(*mut EhFrameIteratorTestULEB128DecodingTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static EH_FRAME_ITERATOR_TEST_ULEB128_DECODING_TEST_VTABLE: rt::Const<(
    rt::VTable<EhFrameIteratorTestULEB128DecodingTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: EhFrameIteratorTestULEB128DecodingTestVtable {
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
pub struct EhFrameIteratorTestSLEB128DecodingPositiveTest {
    pub base: EhFrameIteratorTest,
}

rt::derives!(EhFrameIteratorTestSLEB128DecodingPositiveTest, base: EhFrameIteratorTest);

impl EhFrameIteratorTestSLEB128DecodingPositiveTest {
    pub unsafe fn test_body(&self) {
        let iterator = EhFrameIterator::new(
            EH_FRAME_ITERATOR_TEST_SLEB128_DECODING_POSITIVE_TEST_TEST_BODY_ENCODED.p()[0].p(),
            EH_FRAME_ITERATOR_TEST_SLEB128_DECODING_POSITIVE_TEST_TEST_BODY_ENCODED.p()[0]
                .p()
                .add(rt::len(EH_FRAME_ITERATOR_TEST_SLEB128_DECODING_POSITIVE_TEST_TEST_BODY_ENCODED.p())),
        );
        expect_eq!(
            Ptr::to(&mut 624485),
            Ptr::to(&mut iterator.get_next_s_leb128()),
            i32,
            i32,
            c"624485",
            c"iterator.GetNextSLeb128()",
            c"../../test/unittests/diagnostics/eh-frame-iterator-unittest.cc",
            51
        );
        expect_true_2!(
            iterator.done(),
            c"../../test/unittests/diagnostics/eh-frame-iterator-unittest.cc",
            c"iterator.Done()",
            52
        );
    }
}

pub static EH_FRAME_ITERATOR_TEST_SLEB128_DECODING_POSITIVE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_eh_frame_iterator_test_sleb128_decoding_positive_test_test_info() {
    *EH_FRAME_ITERATOR_TEST_SLEB128_DECODING_POSITIVE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"EhFrameIteratorTest".p(), rt::zeroed!(allocator<i8>))).0), c"SLEB128DecodingPositive".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/diagnostics/eh-frame-iterator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 48)).0), get_type_id_eh_frame_iterator_test(), SuiteApiResolver::<EhFrameIteratorTest>::get_set_up_case_or_suite(c"../../test/unittests/diagnostics/eh-frame-iterator-unittest.cc".p(), 48), SuiteApiResolver::<EhFrameIteratorTest>::get_tear_down_case_or_suite(c"../../test/unittests/diagnostics/eh-frame-iterator-unittest.cc".p(), 48), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrEhFrameIteratorTestSLEB128DecodingPositiveTest>(TestFactoryImpl::<EhFrameIteratorTestSLEB128DecodingPositiveTest>::new_eh_frame_iterator_test_sleb128_decoding_positive_test())).0).release().cast())
    };
}

pub static EH_FRAME_ITERATOR_TEST_SLEB128_DECODING_POSITIVE_TEST_TEST_BODY_ENCODED: rt::Const<[u8; 3]> =
    rt::Const::new([0xE5, 0x8E, 0x26]);

impl EhFrameIteratorTestSLEB128DecodingPositiveTest {
    #[inline]
    pub unsafe fn construct(&self) {
        EhFrameIteratorTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(EH_FRAME_ITERATOR_TEST_SLEB128_DECODING_POSITIVE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { EhFrameIteratorTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameIteratorTestSLEB128DecodingPositiveTestVtable {
    pub destroy: unsafe fn(*mut EhFrameIteratorTestSLEB128DecodingPositiveTest),
    pub delete: unsafe fn(*mut EhFrameIteratorTestSLEB128DecodingPositiveTest),
    pub set_up: unsafe fn(*mut EhFrameIteratorTestSLEB128DecodingPositiveTest),
    pub tear_down: unsafe fn(*mut EhFrameIteratorTestSLEB128DecodingPositiveTest),
    pub test_body: unsafe fn(*mut EhFrameIteratorTestSLEB128DecodingPositiveTest),
    pub setup: unsafe fn(*mut EhFrameIteratorTestSLEB128DecodingPositiveTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static EH_FRAME_ITERATOR_TEST_SLEB128_DECODING_POSITIVE_TEST_VTABLE: rt::Const<(
    rt::VTable<EhFrameIteratorTestSLEB128DecodingPositiveTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: EhFrameIteratorTestSLEB128DecodingPositiveTestVtable {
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
pub struct EhFrameIteratorTestSLEB128DecodingNegativeTest {
    pub base: EhFrameIteratorTest,
}

rt::derives!(EhFrameIteratorTestSLEB128DecodingNegativeTest, base: EhFrameIteratorTest);

impl EhFrameIteratorTestSLEB128DecodingNegativeTest {
    pub unsafe fn test_body(&self) {
        let iterator = EhFrameIterator::new(
            EH_FRAME_ITERATOR_TEST_SLEB128_DECODING_NEGATIVE_TEST_TEST_BODY_ENCODED.p()[0].p(),
            EH_FRAME_ITERATOR_TEST_SLEB128_DECODING_NEGATIVE_TEST_TEST_BODY_ENCODED.p()[0]
                .p()
                .add(rt::len(EH_FRAME_ITERATOR_TEST_SLEB128_DECODING_NEGATIVE_TEST_TEST_BODY_ENCODED.p())),
        );
        expect_eq!(
            Ptr::to(&mut -624485),
            Ptr::to(&mut iterator.get_next_s_leb128()),
            i32,
            i32,
            c"-624485",
            c"iterator.GetNextSLeb128()",
            c"../../test/unittests/diagnostics/eh-frame-iterator-unittest.cc",
            58
        );
        expect_true_2!(
            iterator.done(),
            c"../../test/unittests/diagnostics/eh-frame-iterator-unittest.cc",
            c"iterator.Done()",
            59
        );
    }
}

pub static EH_FRAME_ITERATOR_TEST_SLEB128_DECODING_NEGATIVE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_eh_frame_iterator_test_sleb128_decoding_negative_test_test_info() {
    *EH_FRAME_ITERATOR_TEST_SLEB128_DECODING_NEGATIVE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"EhFrameIteratorTest".p(), rt::zeroed!(allocator<i8>))).0), c"SLEB128DecodingNegative".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/diagnostics/eh-frame-iterator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 55)).0), get_type_id_eh_frame_iterator_test(), SuiteApiResolver::<EhFrameIteratorTest>::get_set_up_case_or_suite(c"../../test/unittests/diagnostics/eh-frame-iterator-unittest.cc".p(), 55), SuiteApiResolver::<EhFrameIteratorTest>::get_tear_down_case_or_suite(c"../../test/unittests/diagnostics/eh-frame-iterator-unittest.cc".p(), 55), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrEhFrameIteratorTestSLEB128DecodingNegativeTest>(TestFactoryImpl::<EhFrameIteratorTestSLEB128DecodingNegativeTest>::new_eh_frame_iterator_test_sleb128_decoding_negative_test())).0).release().cast())
    };
}

pub static EH_FRAME_ITERATOR_TEST_SLEB128_DECODING_NEGATIVE_TEST_TEST_BODY_ENCODED: rt::Const<[u8; 3]> =
    rt::Const::new([0x9B, 0xF1, 0x59]);

impl EhFrameIteratorTestSLEB128DecodingNegativeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        EhFrameIteratorTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(EH_FRAME_ITERATOR_TEST_SLEB128_DECODING_NEGATIVE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { EhFrameIteratorTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameIteratorTestSLEB128DecodingNegativeTestVtable {
    pub destroy: unsafe fn(*mut EhFrameIteratorTestSLEB128DecodingNegativeTest),
    pub delete: unsafe fn(*mut EhFrameIteratorTestSLEB128DecodingNegativeTest),
    pub set_up: unsafe fn(*mut EhFrameIteratorTestSLEB128DecodingNegativeTest),
    pub tear_down: unsafe fn(*mut EhFrameIteratorTestSLEB128DecodingNegativeTest),
    pub test_body: unsafe fn(*mut EhFrameIteratorTestSLEB128DecodingNegativeTest),
    pub setup: unsafe fn(*mut EhFrameIteratorTestSLEB128DecodingNegativeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static EH_FRAME_ITERATOR_TEST_SLEB128_DECODING_NEGATIVE_TEST_VTABLE: rt::Const<(
    rt::VTable<EhFrameIteratorTestSLEB128DecodingNegativeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: EhFrameIteratorTestSLEB128DecodingNegativeTestVtable {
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
