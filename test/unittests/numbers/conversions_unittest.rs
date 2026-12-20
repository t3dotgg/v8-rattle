// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/numbers/conversions-unittest.cc

use crate::imports::nan;
use crate::lib::math::isnan_f64;
use crate::lib::memory::{
    UniquePtrArray_2, UniquePtrConversionsTestBinaryTest, UniquePtrConversionsTestBitField64Test,
    UniquePtrConversionsTestBitFieldTest, UniquePtrConversionsTestDoubleToInt32Test,
    UniquePtrConversionsTestDoubleToStringViewTest, UniquePtrConversionsTestDoubleToWebIDLInt64Test,
    UniquePtrConversionsTestExponentNumberStrTest, UniquePtrConversionsTestHexTest,
    UniquePtrConversionsTestImplicitOctalTest, UniquePtrConversionsTestIntToStringViewTest,
    UniquePtrConversionsTestIntegerStrLiteralTest, UniquePtrConversionsTestLongNumberStrTest,
    UniquePtrConversionsTestMalformedOctalTest, UniquePtrConversionsTestMaximumExponentTest,
    UniquePtrConversionsTestMaximumSignificantDigitsTest, UniquePtrConversionsTestMinimumExponentTest,
    UniquePtrConversionsTestNoHandlesForTryNumberToSizeTest, UniquePtrConversionsTestNonStrDecimalLiteralTest,
    UniquePtrConversionsTestOctalTest, UniquePtrConversionsTestPositiveNumberToUint32Test,
    UniquePtrConversionsTestSpecialIndexParsingTest, UniquePtrConversionsTestTrailingJunkTest,
    UniquePtrConversionsTestTryNumberToSizeWithMaxSizePlusOneTest, allocator, make_unique,
};
use crate::lib::string::{CharTraitsI8, string};
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_13, BIT_FIELD_SHIFT_31, BIT_FIELD_SHIFT_7, BitField};
use crate::src::base::logging::{check, check_eq, check_eq_2, check_eq_4, v8_fatal};
use crate::src::base::vector::{Vector, one_byte_vector};
use crate::src::common::globals::{
    AllocationType, MAX_INT, MAX_SAFE_INTEGER, MAX_SAFE_INTEGER_UINT64, MIN_INT, MIN_SAFE_INTEGER,
};
use crate::src::copies::base::logging::cmp_eq_impl_usize;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, HandleScope, direct_handle_tagged};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::numbers::conversions::{
    ConversionFlag, binary_string_to_double, double_to_int32, double_to_string_view, double_to_web_idl_int64,
    hex_string_to_double, implicit_octal_string_to_double, int_to_string_view, is_special_index,
    octal_string_to_double, positive_number_to_uint32, string_to_double, try_number_to_size,
};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{TaggedObject, TaggedSmi};
use crate::test_::common::copies::src::base::logging::cmp_eq_impl_f64;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_conversions_test;
use crate::test_::unittests::test_utils::{InternalTestWithIsolate, TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionsTest {
    pub base: InternalTestWithIsolate,
}

impl ConversionsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(
            this as *mut InternalTestWithIsolate,
        );
        *(this as *mut *const rt::Table) = rt::table!(CONVERSIONS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InternalTestWithIsolate::destroy_test_with_isolate_with_isolate_scope_mixin(
            this as *mut InternalTestWithIsolate,
        );
    }

    #[inline]
    pub unsafe fn check_non_array_index(this: *mut Self, expected: bool, chars: *const i8) {
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        let string = FactoryBase::<Factory>::new_string_from_ascii_checked(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            chars,
            AllocationType::Young,
        );
        check_eq_4!(expected, is_special_index(string.deref()), c"expected == IsSpecialIndex(*string)");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionsTestVtable {
    pub destroy: unsafe fn(*mut ConversionsTest),
    pub delete: unsafe fn(*mut ConversionsTest),
    pub set_up: unsafe fn(*mut ConversionsTest),
    pub tear_down: unsafe fn(*mut ConversionsTest),
    pub test_body: unsafe fn(*mut ConversionsTest),
    pub setup: unsafe fn(*mut ConversionsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONVERSIONS_TEST_VTABLE: rt::Const<(rt::VTable<ConversionsTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConversionsTestVtable {
        destroy: ConversionsTest::destroy,
        delete: |p0| unsafe {
            ConversionsTest::destroy(p0);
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
pub struct ConversionsTestHexTest {
    pub base: ConversionsTest,
}

impl ConversionsTestHexTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _cmp =
            cmp_eq_impl_f64(0.0, string_to_double(c"0x0".as_ptr(), ConversionFlag::ALLOW_NON_DECIMAL_PREFIX, 0.0));
        rt::check!(_cmp, v8_fatal, c"0.0 == StringToDouble(\"0x0\", ALLOW_NON_DECIMAL_PREFIX)");
        let _cmp =
            cmp_eq_impl_f64(0.0, string_to_double(c"0X0".as_ptr(), ConversionFlag::ALLOW_NON_DECIMAL_PREFIX, 0.0));
        rt::check!(_cmp, v8_fatal, c"0.0 == StringToDouble(\"0X0\", ALLOW_NON_DECIMAL_PREFIX)");
        let _cmp =
            cmp_eq_impl_f64(1.0, string_to_double(c"0x1".as_ptr(), ConversionFlag::ALLOW_NON_DECIMAL_PREFIX, 0.0));
        rt::check!(_cmp, v8_fatal, c"1.0 == StringToDouble(\"0x1\", ALLOW_NON_DECIMAL_PREFIX)");
        let _cmp =
            cmp_eq_impl_f64(16.0, string_to_double(c"0x10".as_ptr(), ConversionFlag::ALLOW_NON_DECIMAL_PREFIX, 0.0));
        rt::check!(_cmp, v8_fatal, c"16.0 == StringToDouble(\"0x10\", ALLOW_NON_DECIMAL_PREFIX)");
        let _cmp =
            cmp_eq_impl_f64(255.0, string_to_double(c"0xFF".as_ptr(), ConversionFlag::ALLOW_NON_DECIMAL_PREFIX, 0.0));
        rt::check!(_cmp, v8_fatal, c"255.0 == StringToDouble(\"0xFF\", ALLOW_NON_DECIMAL_PREFIX)");
        let _cmp =
            cmp_eq_impl_f64(175.0, string_to_double(c"0xAF".as_ptr(), ConversionFlag::ALLOW_NON_DECIMAL_PREFIX, 0.0));
        rt::check!(_cmp, v8_fatal, c"175.0 == StringToDouble(\"0xAF\", ALLOW_NON_DECIMAL_PREFIX)");
        let _cmp = cmp_eq_impl_f64(0.0, hex_string_to_double(one_byte_vector(c"0x0".as_ptr())));
        rt::check!(_cmp, v8_fatal, c"0.0 == HexStringToDouble(base::OneByteVector(\"0x0\"))");
        let _cmp = cmp_eq_impl_f64(0.0, hex_string_to_double(one_byte_vector(c"0X0".as_ptr())));
        rt::check!(_cmp, v8_fatal, c"0.0 == HexStringToDouble(base::OneByteVector(\"0X0\"))");
        let _cmp = cmp_eq_impl_f64(1.0, hex_string_to_double(one_byte_vector(c"0x1".as_ptr())));
        rt::check!(_cmp, v8_fatal, c"1.0 == HexStringToDouble(base::OneByteVector(\"0x1\"))");
        let _cmp = cmp_eq_impl_f64(16.0, hex_string_to_double(one_byte_vector(c"0x10".as_ptr())));
        rt::check!(_cmp, v8_fatal, c"16.0 == HexStringToDouble(base::OneByteVector(\"0x10\"))");
        let _cmp = cmp_eq_impl_f64(255.0, hex_string_to_double(one_byte_vector(c"0xFF".as_ptr())));
        rt::check!(_cmp, v8_fatal, c"255.0 == HexStringToDouble(base::OneByteVector(\"0xFF\"))");
        let _cmp = cmp_eq_impl_f64(175.0, hex_string_to_double(one_byte_vector(c"0xAF".as_ptr())));
        rt::check!(_cmp, v8_fatal, c"175.0 == HexStringToDouble(base::OneByteVector(\"0xAF\"))");
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"ConversionsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"Hex".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                40,
            ))
            .0,
            get_type_id_conversions_test(),
            SuiteApiResolver::<ConversionsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                40,
            ),
            SuiteApiResolver::<ConversionsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                40,
            ),
            UniquePtrConversionsTestHexTest::release(
                &mut rt::scoped(
                    make_unique::<TestFactoryImpl<ConversionsTestHexTest>, UniquePtrConversionsTestHexTest>(
                        TestFactoryImpl::<ConversionsTestHexTest>::new_conversions_test_hex_test(),
                    ),
                )
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl ConversionsTestHexTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ConversionsTest::construct(this as *mut ConversionsTest);
        *(this as *mut *const rt::Table) = rt::table!(CONVERSIONS_TEST_HEX_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ConversionsTest::destroy(this as *mut ConversionsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionsTestHexTestVtable {
    pub destroy: unsafe fn(*mut ConversionsTestHexTest),
    pub delete: unsafe fn(*mut ConversionsTestHexTest),
    pub set_up: unsafe fn(*mut ConversionsTestHexTest),
    pub tear_down: unsafe fn(*mut ConversionsTestHexTest),
    pub test_body: unsafe fn(*mut ConversionsTestHexTest),
    pub setup: unsafe fn(*mut ConversionsTestHexTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONVERSIONS_TEST_HEX_TEST_VTABLE: rt::Const<(rt::VTable<ConversionsTestHexTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConversionsTestHexTestVtable {
            destroy: ConversionsTestHexTest::destroy,
            delete: |p0| unsafe {
                ConversionsTestHexTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: ConversionsTestHexTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionsTestOctalTest {
    pub base: ConversionsTest,
}

impl ConversionsTestOctalTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _cmp =
            cmp_eq_impl_f64(0.0, string_to_double(c"0o0".as_ptr(), ConversionFlag::ALLOW_NON_DECIMAL_PREFIX, 0.0));
        rt::check!(_cmp, v8_fatal, c"0.0 == StringToDouble(\"0o0\", ALLOW_NON_DECIMAL_PREFIX)");
        let _cmp =
            cmp_eq_impl_f64(0.0, string_to_double(c"0O0".as_ptr(), ConversionFlag::ALLOW_NON_DECIMAL_PREFIX, 0.0));
        rt::check!(_cmp, v8_fatal, c"0.0 == StringToDouble(\"0O0\", ALLOW_NON_DECIMAL_PREFIX)");
        let _cmp =
            cmp_eq_impl_f64(1.0, string_to_double(c"0o1".as_ptr(), ConversionFlag::ALLOW_NON_DECIMAL_PREFIX, 0.0));
        rt::check!(_cmp, v8_fatal, c"1.0 == StringToDouble(\"0o1\", ALLOW_NON_DECIMAL_PREFIX)");
        let _cmp =
            cmp_eq_impl_f64(7.0, string_to_double(c"0o7".as_ptr(), ConversionFlag::ALLOW_NON_DECIMAL_PREFIX, 0.0));
        rt::check!(_cmp, v8_fatal, c"7.0 == StringToDouble(\"0o7\", ALLOW_NON_DECIMAL_PREFIX)");
        let _cmp =
            cmp_eq_impl_f64(8.0, string_to_double(c"0o10".as_ptr(), ConversionFlag::ALLOW_NON_DECIMAL_PREFIX, 0.0));
        rt::check!(_cmp, v8_fatal, c"8.0 == StringToDouble(\"0o10\", ALLOW_NON_DECIMAL_PREFIX)");
        let _cmp =
            cmp_eq_impl_f64(63.0, string_to_double(c"0o77".as_ptr(), ConversionFlag::ALLOW_NON_DECIMAL_PREFIX, 0.0));
        rt::check!(_cmp, v8_fatal, c"63.0 == StringToDouble(\"0o77\", ALLOW_NON_DECIMAL_PREFIX)");
        let _cmp = cmp_eq_impl_f64(0.0, octal_string_to_double(one_byte_vector(c"0o0".as_ptr())));
        rt::check!(_cmp, v8_fatal, c"0.0 == OctalStringToDouble(base::OneByteVector(\"0o0\"))");
        let _cmp = cmp_eq_impl_f64(0.0, octal_string_to_double(one_byte_vector(c"0O0".as_ptr())));
        rt::check!(_cmp, v8_fatal, c"0.0 == OctalStringToDouble(base::OneByteVector(\"0O0\"))");
        let _cmp = cmp_eq_impl_f64(1.0, octal_string_to_double(one_byte_vector(c"0o1".as_ptr())));
        rt::check!(_cmp, v8_fatal, c"1.0 == OctalStringToDouble(base::OneByteVector(\"0o1\"))");
        let _cmp = cmp_eq_impl_f64(7.0, octal_string_to_double(one_byte_vector(c"0o7".as_ptr())));
        rt::check!(_cmp, v8_fatal, c"7.0 == OctalStringToDouble(base::OneByteVector(\"0o7\"))");
        let _cmp = cmp_eq_impl_f64(8.0, octal_string_to_double(one_byte_vector(c"0o10".as_ptr())));
        rt::check!(_cmp, v8_fatal, c"8.0 == OctalStringToDouble(base::OneByteVector(\"0o10\"))");
        let _cmp = cmp_eq_impl_f64(63.0, octal_string_to_double(one_byte_vector(c"0o77".as_ptr())));
        rt::check!(_cmp, v8_fatal, c"63.0 == OctalStringToDouble(base::OneByteVector(\"0o77\"))");
        let x: f64 = 1073741824.0; // Power of 2, no rounding errors.
        let _cmp = cmp_eq_impl_f64(
            x * x * x * x * x,
            octal_string_to_double(one_byte_vector(c"0o0100000000000000000000000000000000000000000000000000".as_ptr())),
        );
        rt::check!(_cmp, v8_fatal, c"x * x * x * x * x == OctalStringToDouble(base::OneByteVector(\"0o01\" \"0000000000\" \"0000000000\" \"0000000000\" \"0000000000\" \"0000000000\"))");
    }
}

pub static CONVERSIONS_TEST_OCTAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_conversions_test_octal_test_test_info() {
    *CONVERSIONS_TEST_OCTAL_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"ConversionsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"Octal".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                56,
            ))
            .0,
            get_type_id_conversions_test(),
            SuiteApiResolver::<ConversionsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                56,
            ),
            SuiteApiResolver::<ConversionsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                56,
            ),
            UniquePtrConversionsTestOctalTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<ConversionsTestOctalTest>,
                    UniquePtrConversionsTestOctalTest,
                >(
                    TestFactoryImpl::<ConversionsTestOctalTest>::new_conversions_test_octal_test()
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl ConversionsTestOctalTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ConversionsTest::construct(this as *mut ConversionsTest);
        *(this as *mut *const rt::Table) = rt::table!(CONVERSIONS_TEST_OCTAL_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ConversionsTest::destroy(this as *mut ConversionsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionsTestOctalTestVtable {
    pub destroy: unsafe fn(*mut ConversionsTestOctalTest),
    pub delete: unsafe fn(*mut ConversionsTestOctalTest),
    pub set_up: unsafe fn(*mut ConversionsTestOctalTest),
    pub tear_down: unsafe fn(*mut ConversionsTestOctalTest),
    pub test_body: unsafe fn(*mut ConversionsTestOctalTest),
    pub setup: unsafe fn(*mut ConversionsTestOctalTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONVERSIONS_TEST_OCTAL_TEST_VTABLE: rt::Const<(rt::VTable<ConversionsTestOctalTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConversionsTestOctalTestVtable {
            destroy: ConversionsTestOctalTest::destroy,
            delete: |p0| unsafe {
                ConversionsTestOctalTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: ConversionsTestOctalTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionsTestImplicitOctalTest {
    pub base: ConversionsTest,
}

impl ConversionsTestImplicitOctalTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _cmp = cmp_eq_impl_f64(0.0, implicit_octal_string_to_double(one_byte_vector(c"0".as_ptr())));
        rt::check!(_cmp, v8_fatal, c"0.0 == ImplicitOctalStringToDouble(base::OneByteVector(\"0\"))");
        let _cmp = cmp_eq_impl_f64(0.0, implicit_octal_string_to_double(one_byte_vector(c"00".as_ptr())));
        rt::check!(_cmp, v8_fatal, c"0.0 == ImplicitOctalStringToDouble(base::OneByteVector(\"00\"))");
        let _cmp = cmp_eq_impl_f64(1.0, implicit_octal_string_to_double(one_byte_vector(c"01".as_ptr())));
        rt::check!(_cmp, v8_fatal, c"1.0 == ImplicitOctalStringToDouble(base::OneByteVector(\"01\"))");
        let _cmp = cmp_eq_impl_f64(7.0, implicit_octal_string_to_double(one_byte_vector(c"07".as_ptr())));
        rt::check!(_cmp, v8_fatal, c"7.0 == ImplicitOctalStringToDouble(base::OneByteVector(\"07\"))");
        let _cmp = cmp_eq_impl_f64(8.0, implicit_octal_string_to_double(one_byte_vector(c"010".as_ptr())));
        rt::check!(_cmp, v8_fatal, c"8.0 == ImplicitOctalStringToDouble(base::OneByteVector(\"010\"))");
        let _cmp = cmp_eq_impl_f64(63.0, implicit_octal_string_to_double(one_byte_vector(c"077".as_ptr())));
        rt::check!(_cmp, v8_fatal, c"63.0 == ImplicitOctalStringToDouble(base::OneByteVector(\"077\"))");
        let _cmp = cmp_eq_impl_f64(0.0, string_to_double(c"0".as_ptr(), ConversionFlag::ALLOW_NON_DECIMAL_PREFIX, 0.0));
        rt::check!(_cmp, v8_fatal, c"0.0 == StringToDouble(\"0\", ALLOW_NON_DECIMAL_PREFIX)");
        let _cmp =
            cmp_eq_impl_f64(0.0, string_to_double(c"00".as_ptr(), ConversionFlag::ALLOW_NON_DECIMAL_PREFIX, 0.0));
        rt::check!(_cmp, v8_fatal, c"0.0 == StringToDouble(\"00\", ALLOW_NON_DECIMAL_PREFIX)");
        let _cmp =
            cmp_eq_impl_f64(1.0, string_to_double(c"01".as_ptr(), ConversionFlag::ALLOW_NON_DECIMAL_PREFIX, 0.0));
        rt::check!(_cmp, v8_fatal, c"1.0 == StringToDouble(\"01\", ALLOW_NON_DECIMAL_PREFIX)");
        let _cmp =
            cmp_eq_impl_f64(7.0, string_to_double(c"07".as_ptr(), ConversionFlag::ALLOW_NON_DECIMAL_PREFIX, 0.0));
        rt::check!(_cmp, v8_fatal, c"7.0 == StringToDouble(\"07\", ALLOW_NON_DECIMAL_PREFIX)");
        let _cmp =
            cmp_eq_impl_f64(10.0, string_to_double(c"010".as_ptr(), ConversionFlag::ALLOW_NON_DECIMAL_PREFIX, 0.0));
        rt::check!(_cmp, v8_fatal, c"10.0 == StringToDouble(\"010\", ALLOW_NON_DECIMAL_PREFIX)");
        let _cmp =
            cmp_eq_impl_f64(77.0, string_to_double(c"077".as_ptr(), ConversionFlag::ALLOW_NON_DECIMAL_PREFIX, 0.0));
        rt::check!(_cmp, v8_fatal, c"77.0 == StringToDouble(\"077\", ALLOW_NON_DECIMAL_PREFIX)");
        let x: f64 = 1073741824.0; // Power of 2, no rounding errors.
        let _cmp = cmp_eq_impl_f64(
            x * x * x * x * x,
            implicit_octal_string_to_double(one_byte_vector(
                c"0100000000000000000000000000000000000000000000000000".as_ptr(),
            )),
        );
        rt::check!(_cmp, v8_fatal, c"x * x * x * x * x == ImplicitOctalStringToDouble(base::OneByteVector(\"01\" \"0000000000\" \"0000000000\" \"0000000000\" \"0000000000\" \"0000000000\"))");
    }
}

pub static CONVERSIONS_TEST_IMPLICIT_OCTAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_conversions_test_implicit_octal_test_test_info() {
    *CONVERSIONS_TEST_IMPLICIT_OCTAL_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"ConversionsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"ImplicitOctal".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                81,
            ))
            .0,
            get_type_id_conversions_test(),
            SuiteApiResolver::<ConversionsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                81,
            ),
            SuiteApiResolver::<ConversionsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                81,
            ),
            UniquePtrConversionsTestImplicitOctalTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<ConversionsTestImplicitOctalTest>,
                    UniquePtrConversionsTestImplicitOctalTest,
                >(
                    TestFactoryImpl::<ConversionsTestImplicitOctalTest>::new_conversions_test_implicit_octal_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl ConversionsTestImplicitOctalTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ConversionsTest::construct(this as *mut ConversionsTest);
        *(this as *mut *const rt::Table) = rt::table!(CONVERSIONS_TEST_IMPLICIT_OCTAL_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ConversionsTest::destroy(this as *mut ConversionsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionsTestImplicitOctalTestVtable {
    pub destroy: unsafe fn(*mut ConversionsTestImplicitOctalTest),
    pub delete: unsafe fn(*mut ConversionsTestImplicitOctalTest),
    pub set_up: unsafe fn(*mut ConversionsTestImplicitOctalTest),
    pub tear_down: unsafe fn(*mut ConversionsTestImplicitOctalTest),
    pub test_body: unsafe fn(*mut ConversionsTestImplicitOctalTest),
    pub setup: unsafe fn(*mut ConversionsTestImplicitOctalTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONVERSIONS_TEST_IMPLICIT_OCTAL_TEST_VTABLE: rt::Const<(
    rt::VTable<ConversionsTestImplicitOctalTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConversionsTestImplicitOctalTestVtable {
        destroy: ConversionsTestImplicitOctalTest::destroy,
        delete: |p0| unsafe {
            ConversionsTestImplicitOctalTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ConversionsTestImplicitOctalTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionsTestBinaryTest {
    pub base: ConversionsTest,
}

impl ConversionsTestBinaryTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _cmp =
            cmp_eq_impl_f64(0.0, string_to_double(c"0b0".as_ptr(), ConversionFlag::ALLOW_NON_DECIMAL_PREFIX, 0.0));
        rt::check!(_cmp, v8_fatal, c"0.0 == StringToDouble(\"0b0\", ALLOW_NON_DECIMAL_PREFIX)");
        let _cmp =
            cmp_eq_impl_f64(0.0, string_to_double(c"0B0".as_ptr(), ConversionFlag::ALLOW_NON_DECIMAL_PREFIX, 0.0));
        rt::check!(_cmp, v8_fatal, c"0.0 == StringToDouble(\"0B0\", ALLOW_NON_DECIMAL_PREFIX)");
        let _cmp =
            cmp_eq_impl_f64(1.0, string_to_double(c"0b1".as_ptr(), ConversionFlag::ALLOW_NON_DECIMAL_PREFIX, 0.0));
        rt::check!(_cmp, v8_fatal, c"1.0 == StringToDouble(\"0b1\", ALLOW_NON_DECIMAL_PREFIX)");
        let _cmp =
            cmp_eq_impl_f64(2.0, string_to_double(c"0b10".as_ptr(), ConversionFlag::ALLOW_NON_DECIMAL_PREFIX, 0.0));
        rt::check!(_cmp, v8_fatal, c"2.0 == StringToDouble(\"0b10\", ALLOW_NON_DECIMAL_PREFIX)");
        let _cmp =
            cmp_eq_impl_f64(3.0, string_to_double(c"0b11".as_ptr(), ConversionFlag::ALLOW_NON_DECIMAL_PREFIX, 0.0));
        rt::check!(_cmp, v8_fatal, c"3.0 == StringToDouble(\"0b11\", ALLOW_NON_DECIMAL_PREFIX)");
        let _cmp = cmp_eq_impl_f64(0.0, binary_string_to_double(one_byte_vector(c"0b0".as_ptr())));
        rt::check!(_cmp, v8_fatal, c"0.0 == BinaryStringToDouble(base::OneByteVector(\"0b0\"))");
        let _cmp = cmp_eq_impl_f64(0.0, binary_string_to_double(one_byte_vector(c"0B0".as_ptr())));
        rt::check!(_cmp, v8_fatal, c"0.0 == BinaryStringToDouble(base::OneByteVector(\"0B0\"))");
        let _cmp = cmp_eq_impl_f64(1.0, binary_string_to_double(one_byte_vector(c"0b1".as_ptr())));
        rt::check!(_cmp, v8_fatal, c"1.0 == BinaryStringToDouble(base::OneByteVector(\"0b1\"))");
        let _cmp = cmp_eq_impl_f64(2.0, binary_string_to_double(one_byte_vector(c"0b10".as_ptr())));
        rt::check!(_cmp, v8_fatal, c"2.0 == BinaryStringToDouble(base::OneByteVector(\"0b10\"))");
        let _cmp = cmp_eq_impl_f64(3.0, binary_string_to_double(one_byte_vector(c"0b11".as_ptr())));
        rt::check!(_cmp, v8_fatal, c"3.0 == BinaryStringToDouble(base::OneByteVector(\"0b11\"))");
    }
}

pub static CONVERSIONS_TEST_BINARY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_conversions_test_binary_test_test_info() {
    *CONVERSIONS_TEST_BINARY_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"ConversionsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"Binary".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                106,
            ))
            .0,
            get_type_id_conversions_test(),
            SuiteApiResolver::<ConversionsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                106,
            ),
            SuiteApiResolver::<ConversionsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                106,
            ),
            UniquePtrConversionsTestBinaryTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<ConversionsTestBinaryTest>,
                    UniquePtrConversionsTestBinaryTest,
                >(
                    TestFactoryImpl::<ConversionsTestBinaryTest>::new_conversions_test_binary_test()
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl ConversionsTestBinaryTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ConversionsTest::construct(this as *mut ConversionsTest);
        *(this as *mut *const rt::Table) = rt::table!(CONVERSIONS_TEST_BINARY_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ConversionsTest::destroy(this as *mut ConversionsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionsTestBinaryTestVtable {
    pub destroy: unsafe fn(*mut ConversionsTestBinaryTest),
    pub delete: unsafe fn(*mut ConversionsTestBinaryTest),
    pub set_up: unsafe fn(*mut ConversionsTestBinaryTest),
    pub tear_down: unsafe fn(*mut ConversionsTestBinaryTest),
    pub test_body: unsafe fn(*mut ConversionsTestBinaryTest),
    pub setup: unsafe fn(*mut ConversionsTestBinaryTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONVERSIONS_TEST_BINARY_TEST_VTABLE: rt::Const<(rt::VTable<ConversionsTestBinaryTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConversionsTestBinaryTestVtable {
            destroy: ConversionsTestBinaryTest::destroy,
            delete: |p0| unsafe {
                ConversionsTestBinaryTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: ConversionsTestBinaryTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionsTestMalformedOctalTest {
    pub base: ConversionsTest,
}

impl ConversionsTestMalformedOctalTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _cmp =
            cmp_eq_impl_f64(8.0, string_to_double(c"08".as_ptr(), ConversionFlag::ALLOW_NON_DECIMAL_PREFIX, 0.0));
        rt::check!(_cmp, v8_fatal, c"8.0 == StringToDouble(\"08\", ALLOW_NON_DECIMAL_PREFIX)");
        let _cmp =
            cmp_eq_impl_f64(81.0, string_to_double(c"081".as_ptr(), ConversionFlag::ALLOW_NON_DECIMAL_PREFIX, 0.0));
        rt::check!(_cmp, v8_fatal, c"81.0 == StringToDouble(\"081\", ALLOW_NON_DECIMAL_PREFIX)");
        let _cmp =
            cmp_eq_impl_f64(78.0, string_to_double(c"078".as_ptr(), ConversionFlag::ALLOW_NON_DECIMAL_PREFIX, 0.0));
        rt::check!(_cmp, v8_fatal, c"78.0 == StringToDouble(\"078\", ALLOW_NON_DECIMAL_PREFIX)");
        let _cmp =
            cmp_eq_impl_f64(7.7, string_to_double(c"07.7".as_ptr(), ConversionFlag::ALLOW_NON_DECIMAL_PREFIX, 0.0));
        rt::check!(_cmp, v8_fatal, c"7.7 == StringToDouble(\"07.7\", ALLOW_NON_DECIMAL_PREFIX)");
        let _cmp =
            cmp_eq_impl_f64(7.8, string_to_double(c"07.8".as_ptr(), ConversionFlag::ALLOW_NON_DECIMAL_PREFIX, 0.0));
        rt::check!(_cmp, v8_fatal, c"7.8 == StringToDouble(\"07.8\", ALLOW_NON_DECIMAL_PREFIX)");
        let _cmp =
            cmp_eq_impl_f64(7e8, string_to_double(c"07e8".as_ptr(), ConversionFlag::ALLOW_NON_DECIMAL_PREFIX, 0.0));
        rt::check!(_cmp, v8_fatal, c"7e8 == StringToDouble(\"07e8\", ALLOW_NON_DECIMAL_PREFIX)");
        let _cmp =
            cmp_eq_impl_f64(7e7, string_to_double(c"07e7".as_ptr(), ConversionFlag::ALLOW_NON_DECIMAL_PREFIX, 0.0));
        rt::check!(_cmp, v8_fatal, c"7e7 == StringToDouble(\"07e7\", ALLOW_NON_DECIMAL_PREFIX)");
        let _cmp =
            cmp_eq_impl_f64(8.7, string_to_double(c"08.7".as_ptr(), ConversionFlag::ALLOW_NON_DECIMAL_PREFIX, 0.0));
        rt::check!(_cmp, v8_fatal, c"8.7 == StringToDouble(\"08.7\", ALLOW_NON_DECIMAL_PREFIX)");
        let _cmp =
            cmp_eq_impl_f64(8e7, string_to_double(c"08e7".as_ptr(), ConversionFlag::ALLOW_NON_DECIMAL_PREFIX, 0.0));
        rt::check!(_cmp, v8_fatal, c"8e7 == StringToDouble(\"08e7\", ALLOW_NON_DECIMAL_PREFIX)");
        let _cmp =
            cmp_eq_impl_f64(0.001, string_to_double(c"0.001".as_ptr(), ConversionFlag::ALLOW_NON_DECIMAL_PREFIX, 0.0));
        rt::check!(_cmp, v8_fatal, c"0.001 == StringToDouble(\"0.001\", ALLOW_NON_DECIMAL_PREFIX)");
        let _cmp =
            cmp_eq_impl_f64(0.713, string_to_double(c"0.713".as_ptr(), ConversionFlag::ALLOW_NON_DECIMAL_PREFIX, 0.0));
        rt::check!(_cmp, v8_fatal, c"0.713 == StringToDouble(\"0.713\", ALLOW_NON_DECIMAL_PREFIX)");
    }
}

pub static CONVERSIONS_TEST_MALFORMED_OCTAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_conversions_test_malformed_octal_test_test_info() {
    *CONVERSIONS_TEST_MALFORMED_OCTAL_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"ConversionsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"MalformedOctal".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                120,
            ))
            .0,
            get_type_id_conversions_test(),
            SuiteApiResolver::<ConversionsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                120,
            ),
            SuiteApiResolver::<ConversionsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                120,
            ),
            UniquePtrConversionsTestMalformedOctalTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<ConversionsTestMalformedOctalTest>,
                    UniquePtrConversionsTestMalformedOctalTest,
                >(
                    TestFactoryImpl::<ConversionsTestMalformedOctalTest>::new_conversions_test_malformed_octal_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl ConversionsTestMalformedOctalTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ConversionsTest::construct(this as *mut ConversionsTest);
        *(this as *mut *const rt::Table) = rt::table!(CONVERSIONS_TEST_MALFORMED_OCTAL_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ConversionsTest::destroy(this as *mut ConversionsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionsTestMalformedOctalTestVtable {
    pub destroy: unsafe fn(*mut ConversionsTestMalformedOctalTest),
    pub delete: unsafe fn(*mut ConversionsTestMalformedOctalTest),
    pub set_up: unsafe fn(*mut ConversionsTestMalformedOctalTest),
    pub tear_down: unsafe fn(*mut ConversionsTestMalformedOctalTest),
    pub test_body: unsafe fn(*mut ConversionsTestMalformedOctalTest),
    pub setup: unsafe fn(*mut ConversionsTestMalformedOctalTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONVERSIONS_TEST_MALFORMED_OCTAL_TEST_VTABLE: rt::Const<(
    rt::VTable<ConversionsTestMalformedOctalTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConversionsTestMalformedOctalTestVtable {
        destroy: ConversionsTestMalformedOctalTest::destroy,
        delete: |p0| unsafe {
            ConversionsTestMalformedOctalTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ConversionsTestMalformedOctalTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionsTestTrailingJunkTest {
    pub base: ConversionsTest,
}

impl ConversionsTestTrailingJunkTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _cmp = cmp_eq_impl_f64(8.0, string_to_double(c"8q".as_ptr(), ConversionFlag::ALLOW_TRAILING_JUNK, 0.0));
        rt::check!(_cmp, v8_fatal, c"8.0 == StringToDouble(\"8q\", ALLOW_TRAILING_JUNK)");
        let _cmp = cmp_eq_impl_f64(10.0, string_to_double(c"10e".as_ptr(), ConversionFlag::ALLOW_TRAILING_JUNK, 0.0));
        rt::check!(_cmp, v8_fatal, c"10.0 == StringToDouble(\"10e\", ALLOW_TRAILING_JUNK)");
        let _cmp = cmp_eq_impl_f64(10.0, string_to_double(c"10e-".as_ptr(), ConversionFlag::ALLOW_TRAILING_JUNK, 0.0));
        rt::check!(_cmp, v8_fatal, c"10.0 == StringToDouble(\"10e-\", ALLOW_TRAILING_JUNK)");
    }
}

pub static CONVERSIONS_TEST_TRAILING_JUNK_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_conversions_test_trailing_junk_test_test_info() {
    *CONVERSIONS_TEST_TRAILING_JUNK_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"ConversionsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"TrailingJunk".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                137,
            ))
            .0,
            get_type_id_conversions_test(),
            SuiteApiResolver::<ConversionsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                137,
            ),
            SuiteApiResolver::<ConversionsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                137,
            ),
            UniquePtrConversionsTestTrailingJunkTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<ConversionsTestTrailingJunkTest>,
                    UniquePtrConversionsTestTrailingJunkTest,
                >(
                    TestFactoryImpl::<ConversionsTestTrailingJunkTest>::new_conversions_test_trailing_junk_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl ConversionsTestTrailingJunkTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ConversionsTest::construct(this as *mut ConversionsTest);
        *(this as *mut *const rt::Table) = rt::table!(CONVERSIONS_TEST_TRAILING_JUNK_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ConversionsTest::destroy(this as *mut ConversionsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionsTestTrailingJunkTestVtable {
    pub destroy: unsafe fn(*mut ConversionsTestTrailingJunkTest),
    pub delete: unsafe fn(*mut ConversionsTestTrailingJunkTest),
    pub set_up: unsafe fn(*mut ConversionsTestTrailingJunkTest),
    pub tear_down: unsafe fn(*mut ConversionsTestTrailingJunkTest),
    pub test_body: unsafe fn(*mut ConversionsTestTrailingJunkTest),
    pub setup: unsafe fn(*mut ConversionsTestTrailingJunkTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONVERSIONS_TEST_TRAILING_JUNK_TEST_VTABLE: rt::Const<(rt::VTable<ConversionsTestTrailingJunkTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConversionsTestTrailingJunkTestVtable {
            destroy: ConversionsTestTrailingJunkTest::destroy,
            delete: |p0| unsafe {
                ConversionsTestTrailingJunkTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: ConversionsTestTrailingJunkTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionsTestNonStrDecimalLiteralTest {
    pub base: ConversionsTest,
}

impl ConversionsTestNonStrDecimalLiteralTest {
    pub unsafe fn test_body(this: *mut Self) {
        check!(
            isnan_f64(string_to_double(c" ".as_ptr(), ConversionFlag::NO_CONVERSION_FLAG, f64::NAN)),
            c"std::isnan(StringToDouble(\" \", NO_CONVERSION_FLAG, std::numeric_limits<double>::quiet_NaN()))"
        );
        check!(
            isnan_f64(string_to_double(rt::EMPTY.as_ptr(), ConversionFlag::NO_CONVERSION_FLAG, f64::NAN)),
            c"std::isnan(StringToDouble(\"\", NO_CONVERSION_FLAG, std::numeric_limits<double>::quiet_NaN()))"
        );
        check!(
            isnan_f64(string_to_double(c" ".as_ptr(), ConversionFlag::NO_CONVERSION_FLAG, f64::NAN)),
            c"std::isnan(StringToDouble(\" \", NO_CONVERSION_FLAG, std::numeric_limits<double>::quiet_NaN()))"
        );
        let _cmp = cmp_eq_impl_f64(0.0, string_to_double(rt::EMPTY.as_ptr(), ConversionFlag::NO_CONVERSION_FLAG, 0.0));
        rt::check!(_cmp, v8_fatal, c"0.0 == StringToDouble(\"\", NO_CONVERSION_FLAG)");
        let _cmp = cmp_eq_impl_f64(0.0, string_to_double(c" ".as_ptr(), ConversionFlag::NO_CONVERSION_FLAG, 0.0));
        rt::check!(_cmp, v8_fatal, c"0.0 == StringToDouble(\" \", NO_CONVERSION_FLAG)");
    }
}

pub static CONVERSIONS_TEST_NON_STR_DECIMAL_LITERAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_conversions_test_non_str_decimal_literal_test_test_info() {
    *CONVERSIONS_TEST_NON_STR_DECIMAL_LITERAL_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ConversionsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"NonStrDecimalLiteral".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 143)).0, get_type_id_conversions_test(), SuiteApiResolver::<ConversionsTest>::get_set_up_case_or_suite(c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(), 143), SuiteApiResolver::<ConversionsTest>::get_tear_down_case_or_suite(c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(), 143), UniquePtrConversionsTestNonStrDecimalLiteralTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ConversionsTestNonStrDecimalLiteralTest>, UniquePtrConversionsTestNonStrDecimalLiteralTest>(TestFactoryImpl::<ConversionsTestNonStrDecimalLiteralTest>::new_conversions_test_non_str_decimal_literal_test())).0) as *mut TestFactoryBase)
    };
}

impl ConversionsTestNonStrDecimalLiteralTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ConversionsTest::construct(this as *mut ConversionsTest);
        *(this as *mut *const rt::Table) = rt::table!(CONVERSIONS_TEST_NON_STR_DECIMAL_LITERAL_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ConversionsTest::destroy(this as *mut ConversionsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionsTestNonStrDecimalLiteralTestVtable {
    pub destroy: unsafe fn(*mut ConversionsTestNonStrDecimalLiteralTest),
    pub delete: unsafe fn(*mut ConversionsTestNonStrDecimalLiteralTest),
    pub set_up: unsafe fn(*mut ConversionsTestNonStrDecimalLiteralTest),
    pub tear_down: unsafe fn(*mut ConversionsTestNonStrDecimalLiteralTest),
    pub test_body: unsafe fn(*mut ConversionsTestNonStrDecimalLiteralTest),
    pub setup: unsafe fn(*mut ConversionsTestNonStrDecimalLiteralTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONVERSIONS_TEST_NON_STR_DECIMAL_LITERAL_TEST_VTABLE: rt::Const<(
    rt::VTable<ConversionsTestNonStrDecimalLiteralTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConversionsTestNonStrDecimalLiteralTestVtable {
        destroy: ConversionsTestNonStrDecimalLiteralTest::destroy,
        delete: |p0| unsafe {
            ConversionsTestNonStrDecimalLiteralTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ConversionsTestNonStrDecimalLiteralTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionsTestIntegerStrLiteralTest {
    pub base: ConversionsTest,
}

impl ConversionsTestIntegerStrLiteralTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _cmp = cmp_eq_impl_f64(0.0, string_to_double(c"0.0".as_ptr(), ConversionFlag::NO_CONVERSION_FLAG, 0.0));
        rt::check!(_cmp, v8_fatal, c"0.0 == StringToDouble(\"0.0\", NO_CONVERSION_FLAG)");
        let _cmp = cmp_eq_impl_f64(0.0, string_to_double(c"0".as_ptr(), ConversionFlag::NO_CONVERSION_FLAG, 0.0));
        rt::check!(_cmp, v8_fatal, c"0.0 == StringToDouble(\"0\", NO_CONVERSION_FLAG)");
        let _cmp = cmp_eq_impl_f64(0.0, string_to_double(c"00".as_ptr(), ConversionFlag::NO_CONVERSION_FLAG, 0.0));
        rt::check!(_cmp, v8_fatal, c"0.0 == StringToDouble(\"00\", NO_CONVERSION_FLAG)");
        let _cmp = cmp_eq_impl_f64(0.0, string_to_double(c"000".as_ptr(), ConversionFlag::NO_CONVERSION_FLAG, 0.0));
        rt::check!(_cmp, v8_fatal, c"0.0 == StringToDouble(\"000\", NO_CONVERSION_FLAG)");
        let _cmp = cmp_eq_impl_f64(1.0, string_to_double(c"1".as_ptr(), ConversionFlag::NO_CONVERSION_FLAG, 0.0));
        rt::check!(_cmp, v8_fatal, c"1.0 == StringToDouble(\"1\", NO_CONVERSION_FLAG)");
        let _cmp = cmp_eq_impl_f64(-1.0, string_to_double(c"-1".as_ptr(), ConversionFlag::NO_CONVERSION_FLAG, 0.0));
        rt::check!(_cmp, v8_fatal, c"-1.0 == StringToDouble(\"-1\", NO_CONVERSION_FLAG)");
        let _cmp = cmp_eq_impl_f64(-1.0, string_to_double(c"  -1  ".as_ptr(), ConversionFlag::NO_CONVERSION_FLAG, 0.0));
        rt::check!(_cmp, v8_fatal, c"-1.0 == StringToDouble(\"  -1  \", NO_CONVERSION_FLAG)");
        let _cmp = cmp_eq_impl_f64(1.0, string_to_double(c"  +1  ".as_ptr(), ConversionFlag::NO_CONVERSION_FLAG, 0.0));
        rt::check!(_cmp, v8_fatal, c"1.0 == StringToDouble(\"  +1  \", NO_CONVERSION_FLAG)");
        check!(
            isnan_f64(string_to_double(c"  -  1  ".as_ptr(), ConversionFlag::NO_CONVERSION_FLAG, 0.0)),
            c"std::isnan(StringToDouble(\"  -  1  \", NO_CONVERSION_FLAG))"
        );
        check!(
            isnan_f64(string_to_double(c"  +  1  ".as_ptr(), ConversionFlag::NO_CONVERSION_FLAG, 0.0)),
            c"std::isnan(StringToDouble(\"  +  1  \", NO_CONVERSION_FLAG))"
        );
        let _cmp =
            cmp_eq_impl_f64(0.0, string_to_double(c"0e0".as_ptr(), ConversionFlag::ALLOW_NON_DECIMAL_PREFIX, 0.0));
        rt::check!(_cmp, v8_fatal, c"0.0 == StringToDouble(\"0e0\", ALLOW_NON_DECIMAL_PREFIX)");
        let _cmp =
            cmp_eq_impl_f64(0.0, string_to_double(c"0e1".as_ptr(), ConversionFlag::ALLOW_NON_DECIMAL_PREFIX, 0.0));
        rt::check!(_cmp, v8_fatal, c"0.0 == StringToDouble(\"0e1\", ALLOW_NON_DECIMAL_PREFIX)");
        let _cmp =
            cmp_eq_impl_f64(0.0, string_to_double(c"0e-1".as_ptr(), ConversionFlag::ALLOW_NON_DECIMAL_PREFIX, 0.0));
        rt::check!(_cmp, v8_fatal, c"0.0 == StringToDouble(\"0e-1\", ALLOW_NON_DECIMAL_PREFIX)");
        let _cmp = cmp_eq_impl_f64(
            0.0,
            string_to_double(c"0e-100000".as_ptr(), ConversionFlag::ALLOW_NON_DECIMAL_PREFIX, 0.0),
        );
        rt::check!(_cmp, v8_fatal, c"0.0 == StringToDouble(\"0e-100000\", ALLOW_NON_DECIMAL_PREFIX)");
        let _cmp = cmp_eq_impl_f64(
            0.0,
            string_to_double(c"0e+100000".as_ptr(), ConversionFlag::ALLOW_NON_DECIMAL_PREFIX, 0.0),
        );
        rt::check!(_cmp, v8_fatal, c"0.0 == StringToDouble(\"0e+100000\", ALLOW_NON_DECIMAL_PREFIX)");
        let _cmp =
            cmp_eq_impl_f64(0.0, string_to_double(c"0.".as_ptr(), ConversionFlag::ALLOW_NON_DECIMAL_PREFIX, 0.0));
        rt::check!(_cmp, v8_fatal, c"0.0 == StringToDouble(\"0.\", ALLOW_NON_DECIMAL_PREFIX)");
    }
}

pub static CONVERSIONS_TEST_INTEGER_STR_LITERAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_conversions_test_integer_str_literal_test_test_info() {
    *CONVERSIONS_TEST_INTEGER_STR_LITERAL_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ConversionsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"IntegerStrLiteral".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 154)).0, get_type_id_conversions_test(), SuiteApiResolver::<ConversionsTest>::get_set_up_case_or_suite(c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(), 154), SuiteApiResolver::<ConversionsTest>::get_tear_down_case_or_suite(c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(), 154), UniquePtrConversionsTestIntegerStrLiteralTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ConversionsTestIntegerStrLiteralTest>, UniquePtrConversionsTestIntegerStrLiteralTest>(TestFactoryImpl::<ConversionsTestIntegerStrLiteralTest>::new_conversions_test_integer_str_literal_test())).0) as *mut TestFactoryBase)
    };
}

impl ConversionsTestIntegerStrLiteralTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ConversionsTest::construct(this as *mut ConversionsTest);
        *(this as *mut *const rt::Table) = rt::table!(CONVERSIONS_TEST_INTEGER_STR_LITERAL_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ConversionsTest::destroy(this as *mut ConversionsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionsTestIntegerStrLiteralTestVtable {
    pub destroy: unsafe fn(*mut ConversionsTestIntegerStrLiteralTest),
    pub delete: unsafe fn(*mut ConversionsTestIntegerStrLiteralTest),
    pub set_up: unsafe fn(*mut ConversionsTestIntegerStrLiteralTest),
    pub tear_down: unsafe fn(*mut ConversionsTestIntegerStrLiteralTest),
    pub test_body: unsafe fn(*mut ConversionsTestIntegerStrLiteralTest),
    pub setup: unsafe fn(*mut ConversionsTestIntegerStrLiteralTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONVERSIONS_TEST_INTEGER_STR_LITERAL_TEST_VTABLE: rt::Const<(
    rt::VTable<ConversionsTestIntegerStrLiteralTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConversionsTestIntegerStrLiteralTestVtable {
        destroy: ConversionsTestIntegerStrLiteralTest::destroy,
        delete: |p0| unsafe {
            ConversionsTestIntegerStrLiteralTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ConversionsTestIntegerStrLiteralTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionsTestLongNumberStrTest {
    pub base: ConversionsTest,
}

impl ConversionsTestLongNumberStrTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _cmp =
            cmp_eq_impl_f64(1e10, string_to_double(c"10000000000".as_ptr(), ConversionFlag::NO_CONVERSION_FLAG, 0.0));
        rt::check!(_cmp, v8_fatal, c"1e10 == StringToDouble(\"1\" \"0000000000\", NO_CONVERSION_FLAG)");
        let _cmp = cmp_eq_impl_f64(
            1e20,
            string_to_double(c"100000000000000000000".as_ptr(), ConversionFlag::NO_CONVERSION_FLAG, 0.0),
        );
        rt::check!(_cmp, v8_fatal, c"1e20 == StringToDouble(\"1\" \"0000000000\" \"0000000000\", NO_CONVERSION_FLAG)");
        let _cmp = cmp_eq_impl_f64(
            1e60,
            string_to_double(
                c"1000000000000000000000000000000000000000000000000000000000000".as_ptr(),
                ConversionFlag::NO_CONVERSION_FLAG,
                0.0,
            ),
        );
        rt::check!(_cmp, v8_fatal, c"1e60 == StringToDouble(\"1\" \"0000000000\" \"0000000000\" \"0000000000\" \"0000000000\" \"0000000000\" \"0000000000\", NO_CONVERSION_FLAG)");
        let _cmp = cmp_eq_impl_f64(1e-2, string_to_double(c".01".as_ptr(), ConversionFlag::NO_CONVERSION_FLAG, 0.0));
        rt::check!(_cmp, v8_fatal, c"1e-2 == StringToDouble(\".\" \"0\" \"1\", NO_CONVERSION_FLAG)");
        let _cmp =
            cmp_eq_impl_f64(1e-11, string_to_double(c".00000000001".as_ptr(), ConversionFlag::NO_CONVERSION_FLAG, 0.0));
        rt::check!(_cmp, v8_fatal, c"1e-11 == StringToDouble(\".\" \"0000000000\" \"1\", NO_CONVERSION_FLAG)");
        let _cmp = cmp_eq_impl_f64(
            1e-21,
            string_to_double(c".000000000000000000001".as_ptr(), ConversionFlag::NO_CONVERSION_FLAG, 0.0),
        );
        rt::check!(
            _cmp,
            v8_fatal,
            c"1e-21 == StringToDouble(\".\" \"0000000000\" \"0000000000\" \"1\", NO_CONVERSION_FLAG)"
        );
        let _cmp = cmp_eq_impl_f64(
            1e-61,
            string_to_double(
                c".0000000000000000000000000000000000000000000000000000000000001".as_ptr(),
                ConversionFlag::NO_CONVERSION_FLAG,
                0.0,
            ),
        );
        rt::check!(_cmp, v8_fatal, c"1e-61 == StringToDouble(\".\" \"0000000000\" \"0000000000\" \"0000000000\" \"0000000000\" \"0000000000\" \"0000000000\" \"1\", NO_CONVERSION_FLAG)");
        // x = 24414062505131248.0 and y = 24414062505131252.0 are representable in
        // double. Check chat z = (x + y) / 2 is rounded to x...
        let _cmp = cmp_eq_impl_f64(
            24414062505131248.0,
            string_to_double(c"24414062505131250.0".as_ptr(), ConversionFlag::NO_CONVERSION_FLAG, 0.0),
        );
        rt::check!(
            _cmp,
            v8_fatal,
            c"24414062505131248.0 == StringToDouble(\"24414062505131250.0\", NO_CONVERSION_FLAG)"
        );
        // ... and z = (x + y) / 2 + delta is rounded to y.
        let _cmp = cmp_eq_impl_f64(
            24414062505131252.0,
            string_to_double(c"24414062505131250.000000001".as_ptr(), ConversionFlag::NO_CONVERSION_FLAG, 0.0),
        );
        rt::check!(
            _cmp,
            v8_fatal,
            c"24414062505131252.0 == StringToDouble(\"24414062505131250.000000001\", NO_CONVERSION_FLAG)"
        );
    }
}

pub static CONVERSIONS_TEST_LONG_NUMBER_STR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_conversions_test_long_number_str_test_test_info() {
    *CONVERSIONS_TEST_LONG_NUMBER_STR_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"ConversionsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"LongNumberStr".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                174,
            ))
            .0,
            get_type_id_conversions_test(),
            SuiteApiResolver::<ConversionsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                174,
            ),
            SuiteApiResolver::<ConversionsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                174,
            ),
            UniquePtrConversionsTestLongNumberStrTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<ConversionsTestLongNumberStrTest>,
                    UniquePtrConversionsTestLongNumberStrTest,
                >(
                    TestFactoryImpl::<ConversionsTestLongNumberStrTest>::new_conversions_test_long_number_str_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl ConversionsTestLongNumberStrTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ConversionsTest::construct(this as *mut ConversionsTest);
        *(this as *mut *const rt::Table) = rt::table!(CONVERSIONS_TEST_LONG_NUMBER_STR_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ConversionsTest::destroy(this as *mut ConversionsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionsTestLongNumberStrTestVtable {
    pub destroy: unsafe fn(*mut ConversionsTestLongNumberStrTest),
    pub delete: unsafe fn(*mut ConversionsTestLongNumberStrTest),
    pub set_up: unsafe fn(*mut ConversionsTestLongNumberStrTest),
    pub tear_down: unsafe fn(*mut ConversionsTestLongNumberStrTest),
    pub test_body: unsafe fn(*mut ConversionsTestLongNumberStrTest),
    pub setup: unsafe fn(*mut ConversionsTestLongNumberStrTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONVERSIONS_TEST_LONG_NUMBER_STR_TEST_VTABLE: rt::Const<(
    rt::VTable<ConversionsTestLongNumberStrTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConversionsTestLongNumberStrTestVtable {
        destroy: ConversionsTestLongNumberStrTest::destroy,
        delete: |p0| unsafe {
            ConversionsTestLongNumberStrTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ConversionsTestLongNumberStrTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionsTestMaximumSignificantDigitsTest {
    pub base: ConversionsTest,
}

impl ConversionsTestMaximumSignificantDigitsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut num: [i8; 808] = const {
            rt::chars(b"4.45014771701440202508199667279499186358524265859260511351695091228726223124931264069530541271189424317838013700808305231545782515453032382772695923684574304409936197089118747150815050941806048037511737832041185193533879641611520514874130831632725201246060231058690536206311752656217652146466431814205051640436322226680064743260560117135282915796422274554896821334728738317548403413978098469341510556195293821919814730032341053661708792231510873354131880491105553390278848567812190177545006298062245710295816371174594568773301103242116891776567137054973871082078224775842509670618916870627821633352993761380751142008862499795052791018709663463944015644907297315659352441231715398102212132212018470035807616260163568645811358486831521563686919762403704226016998291015625000000000000000000000000000000000e-308")
        };
        let _cmp = cmp_eq_impl_f64(
            4.4501477170144017780491e-308,
            string_to_double(&raw mut num as *const i8, ConversionFlag::NO_CONVERSION_FLAG, 0.0),
        );
        rt::check!(_cmp, v8_fatal, c"4.4501477170144017780491e-308 == StringToDouble(num, NO_CONVERSION_FLAG)");
        // Changes the result of strtod (at least in glibc implementation).
        num[rt::len(&raw const num) - 8] = b'1' as i8;
        let _cmp = cmp_eq_impl_f64(
            4.4501477170144022721148e-308,
            string_to_double(&raw mut num as *const i8, ConversionFlag::NO_CONVERSION_FLAG, 0.0),
        );
        rt::check!(_cmp, v8_fatal, c"4.4501477170144022721148e-308 == StringToDouble(num, NO_CONVERSION_FLAG)");
    }
}

pub static CONVERSIONS_TEST_MAXIMUM_SIGNIFICANT_DIGITS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_conversions_test_maximum_significant_digits_test_test_info() {
    *CONVERSIONS_TEST_MAXIMUM_SIGNIFICANT_DIGITS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ConversionsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"MaximumSignificantDigits".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 226)).0, get_type_id_conversions_test(), SuiteApiResolver::<ConversionsTest>::get_set_up_case_or_suite(c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(), 226), SuiteApiResolver::<ConversionsTest>::get_tear_down_case_or_suite(c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(), 226), UniquePtrConversionsTestMaximumSignificantDigitsTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ConversionsTestMaximumSignificantDigitsTest>, UniquePtrConversionsTestMaximumSignificantDigitsTest>(TestFactoryImpl::<ConversionsTestMaximumSignificantDigitsTest>::new_conversions_test_maximum_significant_digits_test())).0) as *mut TestFactoryBase)
    };
}

impl ConversionsTestMaximumSignificantDigitsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ConversionsTest::construct(this as *mut ConversionsTest);
        *(this as *mut *const rt::Table) = rt::table!(CONVERSIONS_TEST_MAXIMUM_SIGNIFICANT_DIGITS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ConversionsTest::destroy(this as *mut ConversionsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionsTestMaximumSignificantDigitsTestVtable {
    pub destroy: unsafe fn(*mut ConversionsTestMaximumSignificantDigitsTest),
    pub delete: unsafe fn(*mut ConversionsTestMaximumSignificantDigitsTest),
    pub set_up: unsafe fn(*mut ConversionsTestMaximumSignificantDigitsTest),
    pub tear_down: unsafe fn(*mut ConversionsTestMaximumSignificantDigitsTest),
    pub test_body: unsafe fn(*mut ConversionsTestMaximumSignificantDigitsTest),
    pub setup: unsafe fn(*mut ConversionsTestMaximumSignificantDigitsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONVERSIONS_TEST_MAXIMUM_SIGNIFICANT_DIGITS_TEST_VTABLE: rt::Const<(
    rt::VTable<ConversionsTestMaximumSignificantDigitsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConversionsTestMaximumSignificantDigitsTestVtable {
        destroy: ConversionsTestMaximumSignificantDigitsTest::destroy,
        delete: |p0| unsafe {
            ConversionsTestMaximumSignificantDigitsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ConversionsTestMaximumSignificantDigitsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionsTestMinimumExponentTest {
    pub base: ConversionsTest,
}

impl ConversionsTestMinimumExponentTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Same test but with different point-position.
        let mut num: [i8; 808] = const {
            rt::chars(b"445014771701440202508199667279499186358524265859260511351695091228726223124931264069530541271189424317838013700808305231545782515453032382772695923684574304409936197089118747150815050941806048037511737832041185193533879641611520514874130831632725201246060231058690536206311752656217652146466431814205051640436322226680064743260560117135282915796422274554896821334728738317548403413978098469341510556195293821919814730032341053661708792231510873354131880491105553390278848567812190177545006298062245710295816371174594568773301103242116891776567137054973871082078224775842509670618916870627821633352993761380751142008862499795052791018709663463944015644907297315659352441231715398102212132212018470035807616260163568645811358486831521563686919762403704226016998291015625000000000000000000000000000000000e-1108")
        };
        let _cmp = cmp_eq_impl_f64(
            4.4501477170144017780491e-308,
            string_to_double(&raw mut num as *const i8, ConversionFlag::NO_CONVERSION_FLAG, 0.0),
        );
        rt::check!(_cmp, v8_fatal, c"4.4501477170144017780491e-308 == StringToDouble(num, NO_CONVERSION_FLAG)");
        // Changes the result of strtod (at least in glibc implementation).
        num[rt::len(&raw const num) - 8] = b'1' as i8;
        let _cmp = cmp_eq_impl_f64(
            4.4501477170144022721148e-308,
            string_to_double(&raw mut num as *const i8, ConversionFlag::NO_CONVERSION_FLAG, 0.0),
        );
        rt::check!(_cmp, v8_fatal, c"4.4501477170144022721148e-308 == StringToDouble(num, NO_CONVERSION_FLAG)");
    }
}

pub static CONVERSIONS_TEST_MINIMUM_EXPONENT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_conversions_test_minimum_exponent_test_test_info() {
    *CONVERSIONS_TEST_MINIMUM_EXPONENT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"ConversionsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"MinimumExponent".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                252,
            ))
            .0,
            get_type_id_conversions_test(),
            SuiteApiResolver::<ConversionsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                252,
            ),
            SuiteApiResolver::<ConversionsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                252,
            ),
            UniquePtrConversionsTestMinimumExponentTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<ConversionsTestMinimumExponentTest>,
                    UniquePtrConversionsTestMinimumExponentTest,
                >(
                    TestFactoryImpl::<ConversionsTestMinimumExponentTest>::new_conversions_test_minimum_exponent_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl ConversionsTestMinimumExponentTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ConversionsTest::construct(this as *mut ConversionsTest);
        *(this as *mut *const rt::Table) = rt::table!(CONVERSIONS_TEST_MINIMUM_EXPONENT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ConversionsTest::destroy(this as *mut ConversionsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionsTestMinimumExponentTestVtable {
    pub destroy: unsafe fn(*mut ConversionsTestMinimumExponentTest),
    pub delete: unsafe fn(*mut ConversionsTestMinimumExponentTest),
    pub set_up: unsafe fn(*mut ConversionsTestMinimumExponentTest),
    pub tear_down: unsafe fn(*mut ConversionsTestMinimumExponentTest),
    pub test_body: unsafe fn(*mut ConversionsTestMinimumExponentTest),
    pub setup: unsafe fn(*mut ConversionsTestMinimumExponentTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONVERSIONS_TEST_MINIMUM_EXPONENT_TEST_VTABLE: rt::Const<(
    rt::VTable<ConversionsTestMinimumExponentTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConversionsTestMinimumExponentTestVtable {
        destroy: ConversionsTestMinimumExponentTest::destroy,
        delete: |p0| unsafe {
            ConversionsTestMinimumExponentTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ConversionsTestMinimumExponentTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionsTestMaximumExponentTest {
    pub base: ConversionsTest,
}

impl ConversionsTestMaximumExponentTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut num: [i8; 9] = const { rt::chars(b"0.16e309") };
        let _cmp = cmp_eq_impl_f64(
            1.59999999999999997765e+308,
            string_to_double(&raw mut num as *const i8, ConversionFlag::NO_CONVERSION_FLAG, 0.0),
        );
        rt::check!(_cmp, v8_fatal, c"1.59999999999999997765e+308 == StringToDouble(num, NO_CONVERSION_FLAG)");
    }
}

pub static CONVERSIONS_TEST_MAXIMUM_EXPONENT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_conversions_test_maximum_exponent_test_test_info() {
    *CONVERSIONS_TEST_MAXIMUM_EXPONENT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"ConversionsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"MaximumExponent".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                279,
            ))
            .0,
            get_type_id_conversions_test(),
            SuiteApiResolver::<ConversionsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                279,
            ),
            SuiteApiResolver::<ConversionsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                279,
            ),
            UniquePtrConversionsTestMaximumExponentTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<ConversionsTestMaximumExponentTest>,
                    UniquePtrConversionsTestMaximumExponentTest,
                >(
                    TestFactoryImpl::<ConversionsTestMaximumExponentTest>::new_conversions_test_maximum_exponent_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl ConversionsTestMaximumExponentTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ConversionsTest::construct(this as *mut ConversionsTest);
        *(this as *mut *const rt::Table) = rt::table!(CONVERSIONS_TEST_MAXIMUM_EXPONENT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ConversionsTest::destroy(this as *mut ConversionsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionsTestMaximumExponentTestVtable {
    pub destroy: unsafe fn(*mut ConversionsTestMaximumExponentTest),
    pub delete: unsafe fn(*mut ConversionsTestMaximumExponentTest),
    pub set_up: unsafe fn(*mut ConversionsTestMaximumExponentTest),
    pub tear_down: unsafe fn(*mut ConversionsTestMaximumExponentTest),
    pub test_body: unsafe fn(*mut ConversionsTestMaximumExponentTest),
    pub setup: unsafe fn(*mut ConversionsTestMaximumExponentTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONVERSIONS_TEST_MAXIMUM_EXPONENT_TEST_VTABLE: rt::Const<(
    rt::VTable<ConversionsTestMaximumExponentTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConversionsTestMaximumExponentTestVtable {
        destroy: ConversionsTestMaximumExponentTest::destroy,
        delete: |p0| unsafe {
            ConversionsTestMaximumExponentTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ConversionsTestMaximumExponentTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionsTestExponentNumberStrTest {
    pub base: ConversionsTest,
}

impl ConversionsTestExponentNumberStrTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _cmp = cmp_eq_impl_f64(1e1, string_to_double(c"1e1".as_ptr(), ConversionFlag::NO_CONVERSION_FLAG, 0.0));
        rt::check!(_cmp, v8_fatal, c"1e1 == StringToDouble(\"1e1\", NO_CONVERSION_FLAG)");
        let _cmp = cmp_eq_impl_f64(1e1, string_to_double(c"1e+1".as_ptr(), ConversionFlag::NO_CONVERSION_FLAG, 0.0));
        rt::check!(_cmp, v8_fatal, c"1e1 == StringToDouble(\"1e+1\", NO_CONVERSION_FLAG)");
        let _cmp = cmp_eq_impl_f64(1e-1, string_to_double(c"1e-1".as_ptr(), ConversionFlag::NO_CONVERSION_FLAG, 0.0));
        rt::check!(_cmp, v8_fatal, c"1e-1 == StringToDouble(\"1e-1\", NO_CONVERSION_FLAG)");
        let _cmp =
            cmp_eq_impl_f64(1e100, string_to_double(c"1e+100".as_ptr(), ConversionFlag::NO_CONVERSION_FLAG, 0.0));
        rt::check!(_cmp, v8_fatal, c"1e100 == StringToDouble(\"1e+100\", NO_CONVERSION_FLAG)");
        let _cmp =
            cmp_eq_impl_f64(1e-100, string_to_double(c"1e-100".as_ptr(), ConversionFlag::NO_CONVERSION_FLAG, 0.0));
        rt::check!(_cmp, v8_fatal, c"1e-100 == StringToDouble(\"1e-100\", NO_CONVERSION_FLAG)");
        let _cmp = cmp_eq_impl_f64(
            1e-106,
            string_to_double(c".000001e-100".as_ptr(), ConversionFlag::NO_CONVERSION_FLAG, 0.0),
        );
        rt::check!(_cmp, v8_fatal, c"1e-106 == StringToDouble(\".000001e-100\", NO_CONVERSION_FLAG)");
    }
}

pub static CONVERSIONS_TEST_EXPONENT_NUMBER_STR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_conversions_test_exponent_number_str_test_test_info() {
    *CONVERSIONS_TEST_EXPONENT_NUMBER_STR_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ConversionsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ExponentNumberStr".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 286)).0, get_type_id_conversions_test(), SuiteApiResolver::<ConversionsTest>::get_set_up_case_or_suite(c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(), 286), SuiteApiResolver::<ConversionsTest>::get_tear_down_case_or_suite(c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(), 286), UniquePtrConversionsTestExponentNumberStrTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ConversionsTestExponentNumberStrTest>, UniquePtrConversionsTestExponentNumberStrTest>(TestFactoryImpl::<ConversionsTestExponentNumberStrTest>::new_conversions_test_exponent_number_str_test())).0) as *mut TestFactoryBase)
    };
}

impl ConversionsTestExponentNumberStrTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ConversionsTest::construct(this as *mut ConversionsTest);
        *(this as *mut *const rt::Table) = rt::table!(CONVERSIONS_TEST_EXPONENT_NUMBER_STR_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ConversionsTest::destroy(this as *mut ConversionsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionsTestExponentNumberStrTestVtable {
    pub destroy: unsafe fn(*mut ConversionsTestExponentNumberStrTest),
    pub delete: unsafe fn(*mut ConversionsTestExponentNumberStrTest),
    pub set_up: unsafe fn(*mut ConversionsTestExponentNumberStrTest),
    pub tear_down: unsafe fn(*mut ConversionsTestExponentNumberStrTest),
    pub test_body: unsafe fn(*mut ConversionsTestExponentNumberStrTest),
    pub setup: unsafe fn(*mut ConversionsTestExponentNumberStrTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONVERSIONS_TEST_EXPONENT_NUMBER_STR_TEST_VTABLE: rt::Const<(
    rt::VTable<ConversionsTestExponentNumberStrTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConversionsTestExponentNumberStrTestVtable {
        destroy: ConversionsTestExponentNumberStrTest::destroy,
        delete: |p0| unsafe {
            ConversionsTestExponentNumberStrTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ConversionsTestExponentNumberStrTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionsTestBitFieldTest {
    pub base: ConversionsTest,
}

impl ConversionsTestBitFieldTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut x: u32 = 0;
        // One bit bit field can hold values 0 and 1.
        check!(
            !BitField::<u32, 0, 1, u32>::is_valid::<{ BitField::<u32, 0, 1, u32>::MAX }>(u32::MAX),
            c"!OneBit1::is_valid(static_cast<uint32_t>(-1))"
        );
        check!(
            !BitField::<u32, 7, 1, u32>::is_valid::<{ BitField::<u32, 7, 1, u32>::MAX }>(u32::MAX),
            c"!OneBit2::is_valid(static_cast<uint32_t>(-1))"
        );
        for i in 0..2u32 {
            check!(
                BitField::<u32, 0, 1, u32>::is_valid::<{ BitField::<u32, 0, 1, u32>::MAX }>(i),
                c"OneBit1::is_valid(i)"
            );
            x = BitField::<u32, 0, 1, u32>::encode::<{ BitField::<u32, 0, 1, u32>::MAX }, { BIT_FIELD_SHIFT_0 }>(i);
            check_eq_2!(
                i,
                BitField::<u32, 0, 1, u32>::decode::<{ BitField::<u32, 0, 1, u32>::MASK_U32 }, { BIT_FIELD_SHIFT_0 }>(
                    x
                ),
                c"i == OneBit1::decode(x)"
            );
            check!(
                BitField::<u32, 7, 1, u32>::is_valid::<{ BitField::<u32, 7, 1, u32>::MAX }>(i),
                c"OneBit2::is_valid(i)"
            );
            x = BitField::<u32, 7, 1, u32>::encode::<{ BitField::<u32, 7, 1, u32>::MAX }, { BIT_FIELD_SHIFT_7 }>(i);
            check_eq_2!(
                i,
                BitField::<u32, 7, 1, u32>::decode::<{ BitField::<u32, 7, 1, u32>::MASK_U32 }, { BIT_FIELD_SHIFT_7 }>(
                    x
                ),
                c"i == OneBit2::decode(x)"
            );
        }
        check!(
            !BitField::<u32, 0, 1, u32>::is_valid::<{ BitField::<u32, 0, 1, u32>::MAX }>(2),
            c"!OneBit1::is_valid(2)"
        );
        check!(
            !BitField::<u32, 7, 1, u32>::is_valid::<{ BitField::<u32, 7, 1, u32>::MAX }>(2),
            c"!OneBit2::is_valid(2)"
        );
        // Eight bit bit field can hold values from 0 tp 255.
        check!(
            !BitField::<u32, 0, 8, u32>::is_valid::<{ BitField::<u32, 0, 8, u32>::MAX }>(u32::MAX),
            c"!EightBit1::is_valid(static_cast<uint32_t>(-1))"
        );
        check!(
            !BitField::<u32, 13, 8, u32>::is_valid::<{ BitField::<u32, 13, 8, u32>::MAX }>(u32::MAX),
            c"!EightBit2::is_valid(static_cast<uint32_t>(-1))"
        );
        for i in 0..256u32 {
            check!(
                BitField::<u32, 0, 8, u32>::is_valid::<{ BitField::<u32, 0, 8, u32>::MAX }>(i),
                c"EightBit1::is_valid(i)"
            );
            x = BitField::<u32, 0, 8, u32>::encode::<{ BitField::<u32, 0, 8, u32>::MAX }, { BIT_FIELD_SHIFT_0 }>(i);
            check_eq_2!(
                i,
                BitField::<u32, 0, 8, u32>::decode::<{ BitField::<u32, 0, 8, u32>::MASK_U32 }, { BIT_FIELD_SHIFT_0 }>(
                    x
                ),
                c"i == EightBit1::decode(x)"
            );
            check!(
                BitField::<u32, 13, 8, u32>::is_valid::<{ BitField::<u32, 13, 8, u32>::MAX }>(i),
                c"EightBit2::is_valid(i)"
            );
            x = BitField::<u32, 13, 8, u32>::encode::<{ BitField::<u32, 13, 8, u32>::MAX }, { BIT_FIELD_SHIFT_13 }>(i);
            check_eq_2!(
                i,
                BitField::<u32, 13, 8, u32>::decode::<{ BitField::<u32, 13, 8, u32>::MASK_U32 }, { BIT_FIELD_SHIFT_13 }>(
                    x
                ),
                c"i == EightBit2::decode(x)"
            );
        }
        check!(
            !BitField::<u32, 0, 8, u32>::is_valid::<{ BitField::<u32, 0, 8, u32>::MAX }>(256),
            c"!EightBit1::is_valid(256)"
        );
        check!(
            !BitField::<u32, 13, 8, u32>::is_valid::<{ BitField::<u32, 13, 8, u32>::MAX }>(256),
            c"!EightBit2::is_valid(256)"
        );
    }
}

pub static CONVERSIONS_TEST_BIT_FIELD_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_conversions_test_bit_field_test_test_info() {
    *CONVERSIONS_TEST_BIT_FIELD_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"ConversionsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"BitField".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                300,
            ))
            .0,
            get_type_id_conversions_test(),
            SuiteApiResolver::<ConversionsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                300,
            ),
            SuiteApiResolver::<ConversionsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                300,
            ),
            UniquePtrConversionsTestBitFieldTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<ConversionsTestBitFieldTest>,
                    UniquePtrConversionsTestBitFieldTest,
                >(
                    TestFactoryImpl::<ConversionsTestBitFieldTest>::new_conversions_test_bit_field_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl ConversionsTestBitFieldTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ConversionsTest::construct(this as *mut ConversionsTest);
        *(this as *mut *const rt::Table) = rt::table!(CONVERSIONS_TEST_BIT_FIELD_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ConversionsTest::destroy(this as *mut ConversionsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionsTestBitFieldTestVtable {
    pub destroy: unsafe fn(*mut ConversionsTestBitFieldTest),
    pub delete: unsafe fn(*mut ConversionsTestBitFieldTest),
    pub set_up: unsafe fn(*mut ConversionsTestBitFieldTest),
    pub tear_down: unsafe fn(*mut ConversionsTestBitFieldTest),
    pub test_body: unsafe fn(*mut ConversionsTestBitFieldTest),
    pub setup: unsafe fn(*mut ConversionsTestBitFieldTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONVERSIONS_TEST_BIT_FIELD_TEST_VTABLE: rt::Const<(rt::VTable<ConversionsTestBitFieldTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConversionsTestBitFieldTestVtable {
            destroy: ConversionsTestBitFieldTest::destroy,
            delete: |p0| unsafe {
                ConversionsTestBitFieldTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: ConversionsTestBitFieldTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionsTestBitField64Test {
    pub base: ConversionsTest,
}

impl ConversionsTestBitField64Test {
    pub unsafe fn test_body(this: *mut Self) {
        // Test most significant bits.
        let mut x: usize = 0xE000_0000_0000_0000;
        check!(
            x == BitField::<i32, 61, 3, usize>::encode::<
                { BitField::<i32, 61, 3, usize>::MAX },
                { BitField::<i32, 61, 3, usize>::SHIFT },
            >(7),
            c"x == UpperBits::encode(7)"
        );
        check_eq!(
            7,
            BitField::<i32, 61, 3, usize>::decode::<
                { BitField::<i32, 61, 3, usize>::MASK_I32 },
                { BitField::<i32, 61, 3, usize>::SHIFT },
            >(x),
            c"7 == UpperBits::decode(x)"
        );
        // Test the 32/64-bit boundary bits.
        x = 0x0000_0001_8000_0000;
        check!(
            x == BitField::<i32, 31, 2, usize>::encode::<{ BitField::<i32, 31, 2, usize>::MAX }, { BIT_FIELD_SHIFT_31 }>(
                3
            ),
            c"x == MiddleBits::encode(3)"
        );
        check_eq!(
            3,
            BitField::<i32, 31, 2, usize>::decode::<{ BitField::<i32, 31, 2, usize>::MASK_I32 }, { BIT_FIELD_SHIFT_31 }>(
                x
            ),
            c"3 == MiddleBits::decode(x)"
        );
    }
}

pub static CONVERSIONS_TEST_BIT_FIELD64_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_conversions_test_bit_field64_test_test_info() {
    *CONVERSIONS_TEST_BIT_FIELD64_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"ConversionsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"BitField64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                336,
            ))
            .0,
            get_type_id_conversions_test(),
            SuiteApiResolver::<ConversionsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                336,
            ),
            SuiteApiResolver::<ConversionsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                336,
            ),
            UniquePtrConversionsTestBitField64Test::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<ConversionsTestBitField64Test>,
                    UniquePtrConversionsTestBitField64Test,
                >(
                    TestFactoryImpl::<ConversionsTestBitField64Test>::new_conversions_test_bit_field64_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl ConversionsTestBitField64Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ConversionsTest::construct(this as *mut ConversionsTest);
        *(this as *mut *const rt::Table) = rt::table!(CONVERSIONS_TEST_BIT_FIELD64_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ConversionsTest::destroy(this as *mut ConversionsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionsTestBitField64TestVtable {
    pub destroy: unsafe fn(*mut ConversionsTestBitField64Test),
    pub delete: unsafe fn(*mut ConversionsTestBitField64Test),
    pub set_up: unsafe fn(*mut ConversionsTestBitField64Test),
    pub tear_down: unsafe fn(*mut ConversionsTestBitField64Test),
    pub test_body: unsafe fn(*mut ConversionsTestBitField64Test),
    pub setup: unsafe fn(*mut ConversionsTestBitField64Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONVERSIONS_TEST_BIT_FIELD64_TEST_VTABLE: rt::Const<(rt::VTable<ConversionsTestBitField64TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConversionsTestBitField64TestVtable {
            destroy: ConversionsTestBitField64Test::destroy,
            delete: |p0| unsafe {
                ConversionsTestBitField64Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: ConversionsTestBitField64Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionsTestSpecialIndexParsingTest {
    pub base: ConversionsTest,
}

impl ConversionsTestSpecialIndexParsingTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::i_isolate(this as *const TestWithIsolate)));
        ConversionsTest::check_non_array_index(this as *mut ConversionsTest, false, rt::EMPTY.as_ptr());
        ConversionsTest::check_non_array_index(this as *mut ConversionsTest, false, c"-".as_ptr());
        ConversionsTest::check_non_array_index(this as *mut ConversionsTest, true, c"0".as_ptr());
        ConversionsTest::check_non_array_index(this as *mut ConversionsTest, true, c"-0".as_ptr());
        ConversionsTest::check_non_array_index(this as *mut ConversionsTest, false, c"01".as_ptr());
        ConversionsTest::check_non_array_index(this as *mut ConversionsTest, false, c"-01".as_ptr());
        ConversionsTest::check_non_array_index(this as *mut ConversionsTest, true, c"0.5".as_ptr());
        ConversionsTest::check_non_array_index(this as *mut ConversionsTest, true, c"-0.5".as_ptr());
        ConversionsTest::check_non_array_index(this as *mut ConversionsTest, true, c"1".as_ptr());
        ConversionsTest::check_non_array_index(this as *mut ConversionsTest, true, c"-1".as_ptr());
        ConversionsTest::check_non_array_index(this as *mut ConversionsTest, true, c"10".as_ptr());
        ConversionsTest::check_non_array_index(this as *mut ConversionsTest, true, c"-10".as_ptr());
        ConversionsTest::check_non_array_index(this as *mut ConversionsTest, true, c"NaN".as_ptr());
        ConversionsTest::check_non_array_index(this as *mut ConversionsTest, true, c"Infinity".as_ptr());
        ConversionsTest::check_non_array_index(this as *mut ConversionsTest, true, c"-Infinity".as_ptr());
        ConversionsTest::check_non_array_index(this as *mut ConversionsTest, true, c"4294967295".as_ptr());
        ConversionsTest::check_non_array_index(this as *mut ConversionsTest, true, c"429496.7295".as_ptr());
        ConversionsTest::check_non_array_index(this as *mut ConversionsTest, true, c"1.3333333333333333".as_ptr());
        ConversionsTest::check_non_array_index(this as *mut ConversionsTest, false, c"1.3333333333333339".as_ptr());
        ConversionsTest::check_non_array_index(this as *mut ConversionsTest, true, c"1.333333333333331e+222".as_ptr());
        ConversionsTest::check_non_array_index(
            this as *mut ConversionsTest,
            true,
            c"-1.3333333333333211e+222".as_ptr(),
        );
        ConversionsTest::check_non_array_index(
            this as *mut ConversionsTest,
            false,
            c"-1.3333333333333311e+222".as_ptr(),
        );
        ConversionsTest::check_non_array_index(this as *mut ConversionsTest, true, c"429496.7295".as_ptr());
        ConversionsTest::check_non_array_index(this as *mut ConversionsTest, false, c"43s3".as_ptr());
        ConversionsTest::check_non_array_index(this as *mut ConversionsTest, true, c"4294967296".as_ptr());
        ConversionsTest::check_non_array_index(this as *mut ConversionsTest, true, c"-4294967296".as_ptr());
        ConversionsTest::check_non_array_index(this as *mut ConversionsTest, true, c"999999999999999".as_ptr());
        ConversionsTest::check_non_array_index(this as *mut ConversionsTest, false, c"9999999999999999".as_ptr());
        ConversionsTest::check_non_array_index(this as *mut ConversionsTest, true, c"-999999999999999".as_ptr());
        ConversionsTest::check_non_array_index(this as *mut ConversionsTest, false, c"-9999999999999999".as_ptr());
        ConversionsTest::check_non_array_index(
            this as *mut ConversionsTest,
            false,
            c"42949672964294967296429496729694966".as_ptr(),
        );
    }
}

pub static CONVERSIONS_TEST_SPECIAL_INDEX_PARSING_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_conversions_test_special_index_parsing_test_test_info() {
    *CONVERSIONS_TEST_SPECIAL_INDEX_PARSING_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ConversionsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SpecialIndexParsing".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 350)).0, get_type_id_conversions_test(), SuiteApiResolver::<ConversionsTest>::get_set_up_case_or_suite(c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(), 350), SuiteApiResolver::<ConversionsTest>::get_tear_down_case_or_suite(c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(), 350), UniquePtrConversionsTestSpecialIndexParsingTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ConversionsTestSpecialIndexParsingTest>, UniquePtrConversionsTestSpecialIndexParsingTest>(TestFactoryImpl::<ConversionsTestSpecialIndexParsingTest>::new_conversions_test_special_index_parsing_test())).0) as *mut TestFactoryBase)
    };
}

impl ConversionsTestSpecialIndexParsingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ConversionsTest::construct(this as *mut ConversionsTest);
        *(this as *mut *const rt::Table) = rt::table!(CONVERSIONS_TEST_SPECIAL_INDEX_PARSING_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ConversionsTest::destroy(this as *mut ConversionsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionsTestSpecialIndexParsingTestVtable {
    pub destroy: unsafe fn(*mut ConversionsTestSpecialIndexParsingTest),
    pub delete: unsafe fn(*mut ConversionsTestSpecialIndexParsingTest),
    pub set_up: unsafe fn(*mut ConversionsTestSpecialIndexParsingTest),
    pub tear_down: unsafe fn(*mut ConversionsTestSpecialIndexParsingTest),
    pub test_body: unsafe fn(*mut ConversionsTestSpecialIndexParsingTest),
    pub setup: unsafe fn(*mut ConversionsTestSpecialIndexParsingTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONVERSIONS_TEST_SPECIAL_INDEX_PARSING_TEST_VTABLE: rt::Const<(
    rt::VTable<ConversionsTestSpecialIndexParsingTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConversionsTestSpecialIndexParsingTestVtable {
        destroy: ConversionsTestSpecialIndexParsingTest::destroy,
        delete: |p0| unsafe {
            ConversionsTestSpecialIndexParsingTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ConversionsTestSpecialIndexParsingTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionsTestNoHandlesForTryNumberToSizeTest {
    pub base: ConversionsTest,
}

impl ConversionsTestNoHandlesForTryNumberToSizeTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut result: usize = 0;
        let smi = Smi::from_int(1);
        check!(
            try_number_to_size(TaggedObject::from_tagged_impl(smi.base), &raw mut result),
            c"TryNumberToSize(smi, &result)"
        );
        let _cmp = cmp_eq_impl_usize(result, 1);
        rt::check!(_cmp, v8_fatal, c"result == 1u");
        result = 0;
        {
            let _scope = rt::scoped(HandleScope::new(TestWithIsolate::i_isolate(this as *const TestWithIsolate)));
            let heap_number1 = DirectHandle::<HeapNumber>::from_handle(FactoryBase::<Factory>::new_heap_number_young(
                Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate))
                    as *mut FactoryBase<Factory>,
                2.0,
            ));
            check!(
                try_number_to_size(TaggedObject::from_tagged_impl(heap_number1.deref().base.base), &raw mut result),
                c"TryNumberToSize(*heap_number1, &result)"
            );
            let _cmp = cmp_eq_impl_usize(result, 2);
            rt::check!(_cmp, v8_fatal, c"result == 2u");
            let heap_number2 = DirectHandle::<HeapNumber>::from_handle(FactoryBase::<Factory>::new_heap_number_young(
                Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate))
                    as *mut FactoryBase<Factory>,
                usize::MAX as f64 + 10000.0,
            ));
            check!(
                !try_number_to_size(TaggedObject::from_tagged_impl(heap_number2.deref().base.base), &raw mut result),
                c"!TryNumberToSize(*heap_number2, &result)"
            );
        }
    }
}

pub static CONVERSIONS_TEST_NO_HANDLES_FOR_TRY_NUMBER_TO_SIZE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_conversions_test_no_handles_for_try_number_to_size_test_test_info() {
    *CONVERSIONS_TEST_NO_HANDLES_FOR_TRY_NUMBER_TO_SIZE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ConversionsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"NoHandlesForTryNumberToSize".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 385)).0, get_type_id_conversions_test(), SuiteApiResolver::<ConversionsTest>::get_set_up_case_or_suite(c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(), 385), SuiteApiResolver::<ConversionsTest>::get_tear_down_case_or_suite(c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(), 385), UniquePtrConversionsTestNoHandlesForTryNumberToSizeTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ConversionsTestNoHandlesForTryNumberToSizeTest>, UniquePtrConversionsTestNoHandlesForTryNumberToSizeTest>(TestFactoryImpl::<ConversionsTestNoHandlesForTryNumberToSizeTest>::new_conversions_test_no_handles_for_try_number_to_size_test())).0) as *mut TestFactoryBase)
    };
}

impl ConversionsTestNoHandlesForTryNumberToSizeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ConversionsTest::construct(this as *mut ConversionsTest);
        *(this as *mut *const rt::Table) = rt::table!(CONVERSIONS_TEST_NO_HANDLES_FOR_TRY_NUMBER_TO_SIZE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ConversionsTest::destroy(this as *mut ConversionsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionsTestNoHandlesForTryNumberToSizeTestVtable {
    pub destroy: unsafe fn(*mut ConversionsTestNoHandlesForTryNumberToSizeTest),
    pub delete: unsafe fn(*mut ConversionsTestNoHandlesForTryNumberToSizeTest),
    pub set_up: unsafe fn(*mut ConversionsTestNoHandlesForTryNumberToSizeTest),
    pub tear_down: unsafe fn(*mut ConversionsTestNoHandlesForTryNumberToSizeTest),
    pub test_body: unsafe fn(*mut ConversionsTestNoHandlesForTryNumberToSizeTest),
    pub setup: unsafe fn(*mut ConversionsTestNoHandlesForTryNumberToSizeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONVERSIONS_TEST_NO_HANDLES_FOR_TRY_NUMBER_TO_SIZE_TEST_VTABLE: rt::Const<(
    rt::VTable<ConversionsTestNoHandlesForTryNumberToSizeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConversionsTestNoHandlesForTryNumberToSizeTestVtable {
        destroy: ConversionsTestNoHandlesForTryNumberToSizeTest::destroy,
        delete: |p0| unsafe {
            ConversionsTestNoHandlesForTryNumberToSizeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ConversionsTestNoHandlesForTryNumberToSizeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionsTestTryNumberToSizeWithMaxSizePlusOneTest {
    pub base: ConversionsTest,
}

impl ConversionsTestTryNumberToSizeWithMaxSizePlusOneTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let _scope = rt::scoped(HandleScope::new(TestWithIsolate::i_isolate(this as *const TestWithIsolate)));
            // 1 << 64, larger than the limit of size_t.
            let value: f64 = 18446744073709551616.0;
            let mut result: usize = 0;
            let heap_number = DirectHandle::<HeapNumber>::from_handle(FactoryBase::<Factory>::new_heap_number_young(
                Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate))
                    as *mut FactoryBase<Factory>,
                value,
            ));
            check!(
                !try_number_to_size(TaggedObject::from_tagged_impl(heap_number.deref().base.base), &raw mut result),
                c"!TryNumberToSize(*heap_number, &result)"
            );
        }
    }
}

pub static CONVERSIONS_TEST_TRY_NUMBER_TO_SIZE_WITH_MAX_SIZE_PLUS_ONE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_conversions_test_try_number_to_size_with_max_size_plus_one_test_test_info() {
    *CONVERSIONS_TEST_TRY_NUMBER_TO_SIZE_WITH_MAX_SIZE_PLUS_ONE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"ConversionsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"TryNumberToSizeWithMaxSizePlusOne".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                413,
            ))
            .0,
            get_type_id_conversions_test(),
            SuiteApiResolver::<ConversionsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                413,
            ),
            SuiteApiResolver::<ConversionsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                413,
            ),
            UniquePtrConversionsTestTryNumberToSizeWithMaxSizePlusOneTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<ConversionsTestTryNumberToSizeWithMaxSizePlusOneTest>,
                    UniquePtrConversionsTestTryNumberToSizeWithMaxSizePlusOneTest,
                >(TestFactoryImpl::<
                    ConversionsTestTryNumberToSizeWithMaxSizePlusOneTest,
                >::new_conversions_test_try_number_to_size_with_max_size_plus_one_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl ConversionsTestTryNumberToSizeWithMaxSizePlusOneTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ConversionsTest::construct(this as *mut ConversionsTest);
        *(this as *mut *const rt::Table) =
            rt::table!(CONVERSIONS_TEST_TRY_NUMBER_TO_SIZE_WITH_MAX_SIZE_PLUS_ONE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ConversionsTest::destroy(this as *mut ConversionsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionsTestTryNumberToSizeWithMaxSizePlusOneTestVtable {
    pub destroy: unsafe fn(*mut ConversionsTestTryNumberToSizeWithMaxSizePlusOneTest),
    pub delete: unsafe fn(*mut ConversionsTestTryNumberToSizeWithMaxSizePlusOneTest),
    pub set_up: unsafe fn(*mut ConversionsTestTryNumberToSizeWithMaxSizePlusOneTest),
    pub tear_down: unsafe fn(*mut ConversionsTestTryNumberToSizeWithMaxSizePlusOneTest),
    pub test_body: unsafe fn(*mut ConversionsTestTryNumberToSizeWithMaxSizePlusOneTest),
    pub setup:
        unsafe fn(*mut ConversionsTestTryNumberToSizeWithMaxSizePlusOneTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONVERSIONS_TEST_TRY_NUMBER_TO_SIZE_WITH_MAX_SIZE_PLUS_ONE_TEST_VTABLE: rt::Const<(
    rt::VTable<ConversionsTestTryNumberToSizeWithMaxSizePlusOneTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConversionsTestTryNumberToSizeWithMaxSizePlusOneTestVtable {
        destroy: ConversionsTestTryNumberToSizeWithMaxSizePlusOneTest::destroy,
        delete: |p0| unsafe {
            ConversionsTestTryNumberToSizeWithMaxSizePlusOneTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ConversionsTestTryNumberToSizeWithMaxSizePlusOneTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionsTestPositiveNumberToUint32Test {
    pub base: ConversionsTest,
}

impl ConversionsTestPositiveNumberToUint32Test {
    pub unsafe fn test_body(this: *mut Self) {
        let factory = Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate));
        let max: u32 = u32::MAX;
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::i_isolate(this as *const TestWithIsolate)));
        // Test Smi conversions.
        let mut number = DirectHandle::<Object>::with_object_object(
            TaggedObject::from_tagged_impl(Smi::from_int(0).base),
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
        check_eq_2!(positive_number_to_uint32(number.deref_object()), 0, c"PositiveNumberToUint32(*number) == 0u");
        number = DirectHandle::<Object>::from_direct_handle_smi(direct_handle_tagged::<TaggedSmi, Smi>(
            Smi::from_int(-1),
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        ));
        check_eq_2!(positive_number_to_uint32(number.deref_object()), 0, c"PositiveNumberToUint32(*number) == 0u");
        number = DirectHandle::<Object>::from_direct_handle_smi(direct_handle_tagged::<TaggedSmi, Smi>(
            Smi::from_int(-1),
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        ));
        check_eq_2!(positive_number_to_uint32(number.deref_object()), 0, c"PositiveNumberToUint32(*number) == 0u");
        number = DirectHandle::<Object>::from_direct_handle_smi(direct_handle_tagged::<TaggedSmi, Smi>(
            Smi::from_int(Smi::MIN_VALUE),
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        ));
        check_eq_2!(positive_number_to_uint32(number.deref_object()), 0, c"PositiveNumberToUint32(*number) == 0u");
        number = DirectHandle::<Object>::from_direct_handle_smi(direct_handle_tagged::<TaggedSmi, Smi>(
            Smi::from_int(Smi::MAX_VALUE),
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        ));
        check_eq_2!(
            positive_number_to_uint32(number.deref_object()),
            Smi::MAX_VALUE as u32,
            c"PositiveNumberToUint32(*number) == static_cast<uint32_t>(Smi::kMaxValue)"
        );
        // Test Double conversions.
        number = DirectHandle::<Object>::from_handle_heap_number(FactoryBase::<Factory>::new_heap_number_young(
            factory as *mut FactoryBase<Factory>,
            0.0,
        ));
        check_eq_2!(positive_number_to_uint32(number.deref_object()), 0, c"PositiveNumberToUint32(*number) == 0u");
        number = DirectHandle::<Object>::from_handle_heap_number(FactoryBase::<Factory>::new_heap_number_young(
            factory as *mut FactoryBase<Factory>,
            0.999,
        ));
        check_eq_2!(positive_number_to_uint32(number.deref_object()), 0, c"PositiveNumberToUint32(*number) == 0u");
        number = DirectHandle::<Object>::from_handle_heap_number(FactoryBase::<Factory>::new_heap_number_young(
            factory as *mut FactoryBase<Factory>,
            1.999,
        ));
        check_eq_2!(positive_number_to_uint32(number.deref_object()), 1, c"PositiveNumberToUint32(*number) == 1u");
        number = DirectHandle::<Object>::from_handle_heap_number(FactoryBase::<Factory>::new_heap_number_young(
            factory as *mut FactoryBase<Factory>,
            -12.0,
        ));
        check_eq_2!(positive_number_to_uint32(number.deref_object()), 0, c"PositiveNumberToUint32(*number) == 0u");
        number = DirectHandle::<Object>::from_handle_heap_number(FactoryBase::<Factory>::new_heap_number_young(
            factory as *mut FactoryBase<Factory>,
            12000.0,
        ));
        check_eq_2!(
            positive_number_to_uint32(number.deref_object()),
            12000,
            c"PositiveNumberToUint32(*number) == 12000u"
        );
        number = DirectHandle::<Object>::from_handle_heap_number(FactoryBase::<Factory>::new_heap_number_young(
            factory as *mut FactoryBase<Factory>,
            Smi::MAX_VALUE as f64 + 1.0,
        ));
        check_eq_2!(
            positive_number_to_uint32(number.deref_object()),
            Smi::MAX_VALUE as u32 + 1,
            c"PositiveNumberToUint32(*number) == static_cast<uint32_t>(Smi::kMaxValue) + 1"
        );
        number = DirectHandle::<Object>::from_handle_heap_number(FactoryBase::<Factory>::new_heap_number_young(
            factory as *mut FactoryBase<Factory>,
            max as f64,
        ));
        check_eq_2!(positive_number_to_uint32(number.deref_object()), max, c"PositiveNumberToUint32(*number) == max");
        number = DirectHandle::<Object>::from_handle_heap_number(FactoryBase::<Factory>::new_heap_number_young(
            factory as *mut FactoryBase<Factory>,
            max as f64 * 1e03,
        ));
        check_eq_2!(positive_number_to_uint32(number.deref_object()), max, c"PositiveNumberToUint32(*number) == max");
        number = DirectHandle::<Object>::from_handle_heap_number(FactoryBase::<Factory>::new_heap_number_young(
            factory as *mut FactoryBase<Factory>,
            f64::MAX,
        ));
        check_eq_2!(positive_number_to_uint32(number.deref_object()), max, c"PositiveNumberToUint32(*number) == max");
        number = DirectHandle::<Object>::from_handle_heap_number(FactoryBase::<Factory>::new_heap_number_young(
            factory as *mut FactoryBase<Factory>,
            f64::INFINITY,
        ));
        check_eq_2!(positive_number_to_uint32(number.deref_object()), max, c"PositiveNumberToUint32(*number) == max");
        number = DirectHandle::<Object>::from_handle_heap_number(FactoryBase::<Factory>::new_heap_number_young(
            factory as *mut FactoryBase<Factory>,
            -1.0 * f64::INFINITY,
        ));
        check_eq_2!(positive_number_to_uint32(number.deref_object()), 0, c"PositiveNumberToUint32(*number) == 0u");
        number = DirectHandle::<Object>::from_handle_heap_number(FactoryBase::<Factory>::new_heap_number_young(
            factory as *mut FactoryBase<Factory>,
            nan(rt::EMPTY.as_ptr()),
        ));
        check_eq_2!(positive_number_to_uint32(number.deref_object()), 0, c"PositiveNumberToUint32(*number) == 0u");
    }
}

pub static CONVERSIONS_TEST_POSITIVE_NUMBER_TO_UINT32_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_conversions_test_positive_number_to_uint32_test_test_info() {
    *CONVERSIONS_TEST_POSITIVE_NUMBER_TO_UINT32_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ConversionsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"PositiveNumberToUint32".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 425)).0, get_type_id_conversions_test(), SuiteApiResolver::<ConversionsTest>::get_set_up_case_or_suite(c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(), 425), SuiteApiResolver::<ConversionsTest>::get_tear_down_case_or_suite(c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(), 425), UniquePtrConversionsTestPositiveNumberToUint32Test::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ConversionsTestPositiveNumberToUint32Test>, UniquePtrConversionsTestPositiveNumberToUint32Test>(TestFactoryImpl::<ConversionsTestPositiveNumberToUint32Test>::new_conversions_test_positive_number_to_uint32_test())).0) as *mut TestFactoryBase)
    };
}

impl ConversionsTestPositiveNumberToUint32Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ConversionsTest::construct(this as *mut ConversionsTest);
        *(this as *mut *const rt::Table) = rt::table!(CONVERSIONS_TEST_POSITIVE_NUMBER_TO_UINT32_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ConversionsTest::destroy(this as *mut ConversionsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionsTestPositiveNumberToUint32TestVtable {
    pub destroy: unsafe fn(*mut ConversionsTestPositiveNumberToUint32Test),
    pub delete: unsafe fn(*mut ConversionsTestPositiveNumberToUint32Test),
    pub set_up: unsafe fn(*mut ConversionsTestPositiveNumberToUint32Test),
    pub tear_down: unsafe fn(*mut ConversionsTestPositiveNumberToUint32Test),
    pub test_body: unsafe fn(*mut ConversionsTestPositiveNumberToUint32Test),
    pub setup: unsafe fn(*mut ConversionsTestPositiveNumberToUint32Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONVERSIONS_TEST_POSITIVE_NUMBER_TO_UINT32_TEST_VTABLE: rt::Const<(
    rt::VTable<ConversionsTestPositiveNumberToUint32TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConversionsTestPositiveNumberToUint32TestVtable {
        destroy: ConversionsTestPositiveNumberToUint32Test::destroy,
        delete: |p0| unsafe {
            ConversionsTestPositiveNumberToUint32Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ConversionsTestPositiveNumberToUint32Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// Some random offsets, mostly at 'suspicious' bit boundaries.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntStringPair {
    pub integer: i32,
    pub string: string,
}

impl IntStringPair {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { string::destroy(&raw mut (*this).string); }
}

impl rt::Destroy for IntStringPair {
    #[inline(always)]
    unsafe fn destroy(this: *mut IntStringPair) { IntStringPair::destroy(this) }
}

pub static INT_PAIRS: rt::Global<[IntStringPair; 9]> = rt::Global::zeroed();

pub unsafe fn start_int_pairs() {
    let a = INT_PAIRS.p() as *mut IntStringPair;
    *a = IntStringPair { integer: 0, string: string::with_s(c"0".as_ptr(), rt::zeroed!(allocator<i8>)) };
    *a.add(1) = IntStringPair { integer: 101, string: string::with_s(c"101".as_ptr(), rt::zeroed!(allocator<i8>)) };
    *a.add(2) = IntStringPair { integer: -1, string: string::with_s(c"-1".as_ptr(), rt::zeroed!(allocator<i8>)) };
    *a.add(3) = IntStringPair { integer: 1024, string: string::with_s(c"1024".as_ptr(), rt::zeroed!(allocator<i8>)) };
    *a.add(4) =
        IntStringPair { integer: 200000, string: string::with_s(c"200000".as_ptr(), rt::zeroed!(allocator<i8>)) };
    *a.add(5) = IntStringPair { integer: -1024, string: string::with_s(c"-1024".as_ptr(), rt::zeroed!(allocator<i8>)) };
    *a.add(6) =
        IntStringPair { integer: -200000, string: string::with_s(c"-200000".as_ptr(), rt::zeroed!(allocator<i8>)) };
    *a.add(7) =
        IntStringPair { integer: MIN_INT, string: string::with_s(c"-2147483648".as_ptr(), rt::zeroed!(allocator<i8>)) };
    *a.add(8) =
        IntStringPair { integer: MAX_INT, string: string::with_s(c"2147483647".as_ptr(), rt::zeroed!(allocator<i8>)) };
    rt::at_exit!(INT_PAIRS.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionsTestIntToStringViewTest {
    pub base: ConversionsTest,
}

impl ConversionsTestIntToStringViewTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(UniquePtrArray_2<[i8; 0], *mut i8>, buf = UniquePtrArray_2::<[i8; 0], *mut i8>::with_ptr(rt::operator_new_array(size_of::<[i8; 4096]>()) as *mut i8));
        let mut i: usize = 0;
        while i < rt::len(INT_PAIRS.p()) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare_3::<string, i8, CharTraitsI8, ()>(
                    &raw mut gtest_ar,
                    c"std::string(IntToStringView(int_pairs[i].integer, {buf.get(), 4096}))".as_ptr(),
                    c"int_pairs[i].string".as_ptr(),
                    &rt::scoped(string::with_t(
                        int_to_string_view(
                            (*(INT_PAIRS.p() as *mut IntStringPair).add(i)).integer,
                            Vector::<i8>::with_data(buf.get(), 4096),
                        ),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                    &raw const (*(INT_PAIRS.p() as *mut IntStringPair).add(i)).string,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                            493,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                    return;
                }
            }
            i += 1;
        }
    }
}

pub static CONVERSIONS_TEST_INT_TO_STRING_VIEW_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_conversions_test_int_to_string_view_test_test_info() {
    *CONVERSIONS_TEST_INT_TO_STRING_VIEW_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"ConversionsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"IntToStringView".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                487,
            ))
            .0,
            get_type_id_conversions_test(),
            SuiteApiResolver::<ConversionsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                487,
            ),
            SuiteApiResolver::<ConversionsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                487,
            ),
            UniquePtrConversionsTestIntToStringViewTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<ConversionsTestIntToStringViewTest>,
                    UniquePtrConversionsTestIntToStringViewTest,
                >(
                    TestFactoryImpl::<ConversionsTestIntToStringViewTest>::new_conversions_test_int_to_string_view_test(
                    ),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl ConversionsTestIntToStringViewTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ConversionsTest::construct(this as *mut ConversionsTest);
        *(this as *mut *const rt::Table) = rt::table!(CONVERSIONS_TEST_INT_TO_STRING_VIEW_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ConversionsTest::destroy(this as *mut ConversionsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionsTestIntToStringViewTestVtable {
    pub destroy: unsafe fn(*mut ConversionsTestIntToStringViewTest),
    pub delete: unsafe fn(*mut ConversionsTestIntToStringViewTest),
    pub set_up: unsafe fn(*mut ConversionsTestIntToStringViewTest),
    pub tear_down: unsafe fn(*mut ConversionsTestIntToStringViewTest),
    pub test_body: unsafe fn(*mut ConversionsTestIntToStringViewTest),
    pub setup: unsafe fn(*mut ConversionsTestIntToStringViewTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONVERSIONS_TEST_INT_TO_STRING_VIEW_TEST_VTABLE: rt::Const<(
    rt::VTable<ConversionsTestIntToStringViewTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConversionsTestIntToStringViewTestVtable {
        destroy: ConversionsTestIntToStringViewTest::destroy,
        delete: |p0| unsafe {
            ConversionsTestIntToStringViewTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ConversionsTestIntToStringViewTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoubleStringPair {
    pub number: f64,
    pub string: string,
}

impl DoubleStringPair {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { string::destroy(&raw mut (*this).string); }
}

impl rt::Destroy for DoubleStringPair {
    #[inline(always)]
    unsafe fn destroy(this: *mut DoubleStringPair) { DoubleStringPair::destroy(this) }
}

pub static DOUBLE_PAIRS: rt::Global<[DoubleStringPair; 6]> = rt::Global::zeroed();

pub unsafe fn start_double_pairs() {
    let a = DOUBLE_PAIRS.p() as *mut DoubleStringPair;
    *a = DoubleStringPair { number: 0.0, string: string::with_s(c"0".as_ptr(), rt::zeroed!(allocator<i8>)) };
    *a.add(1) = DoubleStringPair {
        number: MIN_INT as f64,
        string: string::with_s(c"-2147483648".as_ptr(), rt::zeroed!(allocator<i8>)),
    };
    *a.add(2) = DoubleStringPair {
        number: MAX_INT as f64,
        string: string::with_s(c"2147483647".as_ptr(), rt::zeroed!(allocator<i8>)),
    };
    *a.add(3) = DoubleStringPair { number: -0.0, string: string::with_s(c"0".as_ptr(), rt::zeroed!(allocator<i8>)) };
    *a.add(4) = DoubleStringPair { number: 1.1, string: string::with_s(c"1.1".as_ptr(), rt::zeroed!(allocator<i8>)) };
    *a.add(5) = DoubleStringPair { number: 0.1, string: string::with_s(c"0.1".as_ptr(), rt::zeroed!(allocator<i8>)) };
    rt::at_exit!(DOUBLE_PAIRS.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionsTestDoubleToStringViewTest {
    pub base: ConversionsTest,
}

impl ConversionsTestDoubleToStringViewTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(UniquePtrArray_2<[i8; 0], *mut i8>, buf = UniquePtrArray_2::<[i8; 0], *mut i8>::with_ptr(rt::operator_new_array(size_of::<[i8; 4096]>()) as *mut i8));
        let mut i: usize = 0;
        while i < rt::len(DOUBLE_PAIRS.p()) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare_3::<string, i8, CharTraitsI8, ()>(
                    &raw mut gtest_ar,
                    c"std::string(DoubleToStringView(double_pairs[i].number, {buf.get(), 4096}))".as_ptr(),
                    c"double_pairs[i].string".as_ptr(),
                    &rt::scoped(string::with_t(
                        double_to_string_view(
                            (*(DOUBLE_PAIRS.p() as *mut DoubleStringPair).add(i)).number,
                            Vector::<i8>::with_data(buf.get(), 4096),
                        ),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                    &raw const (*(DOUBLE_PAIRS.p() as *mut DoubleStringPair).add(i)).string,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                            518,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                    return;
                }
            }
            i += 1;
        }
    }
}

pub static CONVERSIONS_TEST_DOUBLE_TO_STRING_VIEW_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_conversions_test_double_to_string_view_test_test_info() {
    *CONVERSIONS_TEST_DOUBLE_TO_STRING_VIEW_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ConversionsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"DoubleToStringView".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 512)).0, get_type_id_conversions_test(), SuiteApiResolver::<ConversionsTest>::get_set_up_case_or_suite(c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(), 512), SuiteApiResolver::<ConversionsTest>::get_tear_down_case_or_suite(c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(), 512), UniquePtrConversionsTestDoubleToStringViewTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ConversionsTestDoubleToStringViewTest>, UniquePtrConversionsTestDoubleToStringViewTest>(TestFactoryImpl::<ConversionsTestDoubleToStringViewTest>::new_conversions_test_double_to_string_view_test())).0) as *mut TestFactoryBase)
    };
}

impl ConversionsTestDoubleToStringViewTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ConversionsTest::construct(this as *mut ConversionsTest);
        *(this as *mut *const rt::Table) = rt::table!(CONVERSIONS_TEST_DOUBLE_TO_STRING_VIEW_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ConversionsTest::destroy(this as *mut ConversionsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionsTestDoubleToStringViewTestVtable {
    pub destroy: unsafe fn(*mut ConversionsTestDoubleToStringViewTest),
    pub delete: unsafe fn(*mut ConversionsTestDoubleToStringViewTest),
    pub set_up: unsafe fn(*mut ConversionsTestDoubleToStringViewTest),
    pub tear_down: unsafe fn(*mut ConversionsTestDoubleToStringViewTest),
    pub test_body: unsafe fn(*mut ConversionsTestDoubleToStringViewTest),
    pub setup: unsafe fn(*mut ConversionsTestDoubleToStringViewTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONVERSIONS_TEST_DOUBLE_TO_STRING_VIEW_TEST_VTABLE: rt::Const<(
    rt::VTable<ConversionsTestDoubleToStringViewTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConversionsTestDoubleToStringViewTestVtable {
        destroy: ConversionsTestDoubleToStringViewTest::destroy,
        delete: |p0| unsafe {
            ConversionsTestDoubleToStringViewTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ConversionsTestDoubleToStringViewTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoubleInt32Pair {
    pub number: f64,
    pub integer: i32,
}

pub static DOUBLE_INT32_PAIRS: rt::Global<[DoubleInt32Pair; 14]> = rt::Global::new([
    DoubleInt32Pair { number: 0.0, integer: 0 },
    DoubleInt32Pair { number: -0.0, integer: 0 },
    DoubleInt32Pair { number: f64::NAN, integer: 0 },
    DoubleInt32Pair { number: f64::INFINITY, integer: 0 },
    DoubleInt32Pair { number: f64::NEG_INFINITY, integer: 0 },
    DoubleInt32Pair { number: 3.14, integer: 3 },
    DoubleInt32Pair { number: 1.99, integer: 1 },
    DoubleInt32Pair { number: -1.99, integer: -1 },
    DoubleInt32Pair { number: -2147483648.0, integer: MIN_INT },
    DoubleInt32Pair { number: 2147483647.0, integer: MAX_INT },
    DoubleInt32Pair { number: MAX_SAFE_INTEGER, integer: -1 },
    DoubleInt32Pair { number: MIN_SAFE_INTEGER, integer: 1 },
    DoubleInt32Pair { number: 9007199254740992.0, integer: 0 },
    DoubleInt32Pair { number: -9007199254740992.0, integer: 0 },
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionsTestDoubleToInt32Test {
    pub base: ConversionsTest,
}

impl ConversionsTestDoubleToInt32Test {
    pub unsafe fn test_body(this: *mut Self) {
        let mut i: usize = 0;
        while i < rt::len(DOUBLE_INT32_PAIRS.p()) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<i32, i32>(
                    &raw mut gtest_ar,
                    c"DoubleToInt32(double_int32_pairs[i].number)".as_ptr(),
                    c"double_int32_pairs[i].integer".as_ptr(),
                    &double_to_int32((*(DOUBLE_INT32_PAIRS.p() as *mut DoubleInt32Pair).add(i)).number),
                    &raw const (*(DOUBLE_INT32_PAIRS.p() as *mut DoubleInt32Pair).add(i)).integer,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                            547,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                    return;
                }
            }
            i += 1;
        }
    }
}

pub static CONVERSIONS_TEST_DOUBLE_TO_INT32_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_conversions_test_double_to_int32_test_test_info() {
    *CONVERSIONS_TEST_DOUBLE_TO_INT32_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"ConversionsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"DoubleToInt32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                544,
            ))
            .0,
            get_type_id_conversions_test(),
            SuiteApiResolver::<ConversionsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                544,
            ),
            SuiteApiResolver::<ConversionsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                544,
            ),
            UniquePtrConversionsTestDoubleToInt32Test::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<ConversionsTestDoubleToInt32Test>,
                    UniquePtrConversionsTestDoubleToInt32Test,
                >(
                    TestFactoryImpl::<ConversionsTestDoubleToInt32Test>::new_conversions_test_double_to_int32_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl ConversionsTestDoubleToInt32Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ConversionsTest::construct(this as *mut ConversionsTest);
        *(this as *mut *const rt::Table) = rt::table!(CONVERSIONS_TEST_DOUBLE_TO_INT32_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ConversionsTest::destroy(this as *mut ConversionsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionsTestDoubleToInt32TestVtable {
    pub destroy: unsafe fn(*mut ConversionsTestDoubleToInt32Test),
    pub delete: unsafe fn(*mut ConversionsTestDoubleToInt32Test),
    pub set_up: unsafe fn(*mut ConversionsTestDoubleToInt32Test),
    pub tear_down: unsafe fn(*mut ConversionsTestDoubleToInt32Test),
    pub test_body: unsafe fn(*mut ConversionsTestDoubleToInt32Test),
    pub setup: unsafe fn(*mut ConversionsTestDoubleToInt32Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONVERSIONS_TEST_DOUBLE_TO_INT32_TEST_VTABLE: rt::Const<(
    rt::VTable<ConversionsTestDoubleToInt32TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConversionsTestDoubleToInt32TestVtable {
        destroy: ConversionsTestDoubleToInt32Test::destroy,
        delete: |p0| unsafe {
            ConversionsTestDoubleToInt32Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ConversionsTestDoubleToInt32Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoubleInt64Pair {
    pub number: f64,
    pub integer: isize,
}

pub static DOUBLE_INT64_PAIRS: rt::Global<[DoubleInt64Pair; 15]> = rt::Global::new([
    DoubleInt64Pair { number: 0.0, integer: 0 },
    DoubleInt64Pair { number: -0.0, integer: 0 },
    DoubleInt64Pair { number: f64::NAN, integer: 0 },
    DoubleInt64Pair { number: f64::INFINITY, integer: 0 },
    DoubleInt64Pair { number: f64::NEG_INFINITY, integer: 0 },
    DoubleInt64Pair { number: 3.14, integer: 3 },
    DoubleInt64Pair { number: 1.99, integer: 1 },
    DoubleInt64Pair { number: -1.99, integer: -1 },
    DoubleInt64Pair { number: MIN_SAFE_INTEGER, integer: -9007199254740991 },
    DoubleInt64Pair { number: MAX_SAFE_INTEGER, integer: MAX_SAFE_INTEGER_UINT64 as isize },
    DoubleInt64Pair { number: -9007199254740992.0, integer: -9007199254740992 },
    DoubleInt64Pair { number: 9007199254740992.0, integer: MAX_SAFE_INTEGER_UINT64 as isize + 1 },
    DoubleInt64Pair { number: -9.223372036854776e18, integer: isize::MIN },
    DoubleInt64Pair { number: 9.223372036854776e18, integer: isize::MIN },
    DoubleInt64Pair { number: 9.223372036854775e18, integer: (1isize << 63).wrapping_sub(1024) },
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionsTestDoubleToWebIDLInt64Test {
    pub base: ConversionsTest,
}

impl ConversionsTestDoubleToWebIDLInt64Test {
    pub unsafe fn test_body(this: *mut Self) {
        let mut i: usize = 0;
        while i < rt::len(DOUBLE_INT64_PAIRS.p()) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare_isize(
                    &raw mut gtest_ar,
                    c"DoubleToWebIDLInt64(double_int64_pairs[i].number)".as_ptr(),
                    c"double_int64_pairs[i].integer".as_ptr(),
                    double_to_web_idl_int64((*(DOUBLE_INT64_PAIRS.p() as *mut DoubleInt64Pair).add(i)).number),
                    (*(DOUBLE_INT64_PAIRS.p() as *mut DoubleInt64Pair).add(i)).integer,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                            580,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                    return;
                }
            }
            i += 1;
        }
    }
}

pub static CONVERSIONS_TEST_DOUBLE_TO_WEB_IDL_INT64_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_conversions_test_double_to_web_idl_int64_test_test_info() {
    *CONVERSIONS_TEST_DOUBLE_TO_WEB_IDL_INT64_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ConversionsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"DoubleToWebIDLInt64".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 577)).0, get_type_id_conversions_test(), SuiteApiResolver::<ConversionsTest>::get_set_up_case_or_suite(c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(), 577), SuiteApiResolver::<ConversionsTest>::get_tear_down_case_or_suite(c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(), 577), UniquePtrConversionsTestDoubleToWebIDLInt64Test::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ConversionsTestDoubleToWebIDLInt64Test>, UniquePtrConversionsTestDoubleToWebIDLInt64Test>(TestFactoryImpl::<ConversionsTestDoubleToWebIDLInt64Test>::new_conversions_test_double_to_web_idl_int64_test())).0) as *mut TestFactoryBase)
    };
}

impl ConversionsTestDoubleToWebIDLInt64Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ConversionsTest::construct(this as *mut ConversionsTest);
        *(this as *mut *const rt::Table) = rt::table!(CONVERSIONS_TEST_DOUBLE_TO_WEB_IDL_INT64_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ConversionsTest::destroy(this as *mut ConversionsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionsTestDoubleToWebIDLInt64TestVtable {
    pub destroy: unsafe fn(*mut ConversionsTestDoubleToWebIDLInt64Test),
    pub delete: unsafe fn(*mut ConversionsTestDoubleToWebIDLInt64Test),
    pub set_up: unsafe fn(*mut ConversionsTestDoubleToWebIDLInt64Test),
    pub tear_down: unsafe fn(*mut ConversionsTestDoubleToWebIDLInt64Test),
    pub test_body: unsafe fn(*mut ConversionsTestDoubleToWebIDLInt64Test),
    pub setup: unsafe fn(*mut ConversionsTestDoubleToWebIDLInt64Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONVERSIONS_TEST_DOUBLE_TO_WEB_IDL_INT64_TEST_VTABLE: rt::Const<(
    rt::VTable<ConversionsTestDoubleToWebIDLInt64TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConversionsTestDoubleToWebIDLInt64TestVtable {
        destroy: ConversionsTestDoubleToWebIDLInt64Test::destroy,
        delete: |p0| unsafe {
            ConversionsTestDoubleToWebIDLInt64Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ConversionsTestDoubleToWebIDLInt64Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
