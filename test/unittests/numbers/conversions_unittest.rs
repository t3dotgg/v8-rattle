// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/numbers/conversions-unittest.cc

use crate::imports::nan;
use crate::lib::__math::traits::isnan_f64;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_2ab5_02ab5, __Cr_unique_ptr_3bd4_43bd4, __Cr_unique_ptr_5b9b_45b9b,
    __Cr_unique_ptr_97e2_a00e393384cd97e2, make_unique_T_712, unique_ptr_0b39, unique_ptr_1dc6, unique_ptr_2392,
    unique_ptr_3f8f, unique_ptr_44e9, unique_ptr_4a11, unique_ptr_5bc4, unique_ptr_6105, unique_ptr_822d,
    unique_ptr_95a5, unique_ptr_a2eb, unique_ptr_b25f, unique_ptr_b7a0, unique_ptr_be6e, unique_ptr_c41b,
    unique_ptr_c921, unique_ptr_cae3, unique_ptr_dd3b, unique_ptr_f2c6, unique_ptr_i8_array,
};
use crate::lib::string::string;
use crate::src::base::bit_field::{
    BitField_i32_31_2_usize, BitField_i32_61_3_usize, BitField_u32_0_1, BitField_u32_0_8, BitField_u32_13_8,
    BitField_u32_7_1, base_kShift_0b8df, base_kShift_185f4, base_kShift_6949d, base_kShift_b0fcb,
};
use crate::src::base::logging::{CmpEQImpl_bool_bool, V8_Fatal, base_CmpEQImpl_T_T_424_52daf, base_CmpEQImpl_T_T_424_88ed3};
use crate::src::base::vector::{OneByteVector, base_Vector_02473};
use crate::src::common::globals::{
    allocation_type, kMaxInt, kMaxSafeInteger, kMaxSafeIntegerUint64, kMinInt, kMinSafeInteger,
};
use crate::src::copies::base::logging::CmpEQImpl_usize_u32;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, HandleScope, direct_handle_Smi};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::numbers::conversions::{
    ALLOW_NON_DECIMAL_PREFIX, ALLOW_TRAILING_JUNK, BinaryStringToDouble, DoubleToInt32, DoubleToStringView,
    DoubleToWebIDLInt64, HexStringToDouble, ImplicitOctalStringToDouble, IntToStringView, IsSpecialIndex,
    NO_CONVERSION_FLAG, OctalStringToDouble, PositiveNumberToUint32, StringToDouble, TryNumberToSize,
};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::Tagged_Object;
use crate::test_::common::copies::src::base::logging::CmpEQImpl_f64_f64;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_ConversionsTest;
use crate::test_::unittests::test_utils::{
    WithInternalIsolateMixin, WithIsolateMixin_TestWithPlatform, WithIsolateScopeMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionsTest {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionsTest_vtable {
    pub destroy: unsafe fn(*mut ConversionsTest),
    pub delete: unsafe fn(*mut ConversionsTest),
    pub SetUp: unsafe fn(*mut ConversionsTest),
    pub TearDown: unsafe fn(*mut ConversionsTest),
    pub TestBody: unsafe fn(*mut ConversionsTest),
    pub Setup: unsafe fn(*mut ConversionsTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConversionsTest_VTABLE: rt::Const<(rt::VTable<ConversionsTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConversionsTest_vtable {
        destroy: ConversionsTest::dtor,
        delete: |p0| unsafe {
            ConversionsTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ConversionsTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) = &raw const ConversionsTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }

    #[inline]
    pub unsafe fn CheckNonArrayIndex(this: *mut Self, expected: bool, chars: *const i8) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let string = FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            chars,
            allocation_type::kYoung,
        );
        let _cmp = CmpEQImpl_bool_bool(expected, IsSpecialIndex(string.internal_op_deref_const_a21ff()));
        rt::check!(_cmp, V8_Fatal, c"expected == IsSpecialIndex(*string)");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionsTest_Hex_Test {
    pub base: ConversionsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionsTest_Hex_Test_vtable {
    pub destroy: unsafe fn(*mut ConversionsTest_Hex_Test),
    pub delete: unsafe fn(*mut ConversionsTest_Hex_Test),
    pub SetUp: unsafe fn(*mut ConversionsTest_Hex_Test),
    pub TearDown: unsafe fn(*mut ConversionsTest_Hex_Test),
    pub TestBody: unsafe fn(*mut ConversionsTest_Hex_Test),
    pub Setup: unsafe fn(*mut ConversionsTest_Hex_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConversionsTest_Hex_Test_VTABLE: rt::Const<(rt::VTable<ConversionsTest_Hex_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConversionsTest_Hex_Test_vtable {
            destroy: ConversionsTest_Hex_Test::dtor,
            delete: |p0| unsafe {
                ConversionsTest_Hex_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: ConversionsTest_Hex_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl ConversionsTest_Hex_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ConversionsTest::ctor(this as *mut ConversionsTest);
        *(this as *mut *const rt::Table) = &raw const ConversionsTest_Hex_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _cmp = CmpEQImpl_f64_f64(0.0, StringToDouble(c"0x0".as_ptr(), ALLOW_NON_DECIMAL_PREFIX, 0.0));
        rt::check!(_cmp, V8_Fatal, c"0.0 == StringToDouble(\"0x0\", ALLOW_NON_DECIMAL_PREFIX)");
        let _cmp = CmpEQImpl_f64_f64(0.0, StringToDouble(c"0X0".as_ptr(), ALLOW_NON_DECIMAL_PREFIX, 0.0));
        rt::check!(_cmp, V8_Fatal, c"0.0 == StringToDouble(\"0X0\", ALLOW_NON_DECIMAL_PREFIX)");
        let _cmp = CmpEQImpl_f64_f64(1.0, StringToDouble(c"0x1".as_ptr(), ALLOW_NON_DECIMAL_PREFIX, 0.0));
        rt::check!(_cmp, V8_Fatal, c"1.0 == StringToDouble(\"0x1\", ALLOW_NON_DECIMAL_PREFIX)");
        let _cmp = CmpEQImpl_f64_f64(16.0, StringToDouble(c"0x10".as_ptr(), ALLOW_NON_DECIMAL_PREFIX, 0.0));
        rt::check!(_cmp, V8_Fatal, c"16.0 == StringToDouble(\"0x10\", ALLOW_NON_DECIMAL_PREFIX)");
        let _cmp = CmpEQImpl_f64_f64(255.0, StringToDouble(c"0xFF".as_ptr(), ALLOW_NON_DECIMAL_PREFIX, 0.0));
        rt::check!(_cmp, V8_Fatal, c"255.0 == StringToDouble(\"0xFF\", ALLOW_NON_DECIMAL_PREFIX)");
        let _cmp = CmpEQImpl_f64_f64(175.0, StringToDouble(c"0xAF".as_ptr(), ALLOW_NON_DECIMAL_PREFIX, 0.0));
        rt::check!(_cmp, V8_Fatal, c"175.0 == StringToDouble(\"0xAF\", ALLOW_NON_DECIMAL_PREFIX)");
        let _cmp = CmpEQImpl_f64_f64(0.0, HexStringToDouble(OneByteVector(c"0x0".as_ptr())));
        rt::check!(_cmp, V8_Fatal, c"0.0 == HexStringToDouble(base::OneByteVector(\"0x0\"))");
        let _cmp = CmpEQImpl_f64_f64(0.0, HexStringToDouble(OneByteVector(c"0X0".as_ptr())));
        rt::check!(_cmp, V8_Fatal, c"0.0 == HexStringToDouble(base::OneByteVector(\"0X0\"))");
        let _cmp = CmpEQImpl_f64_f64(1.0, HexStringToDouble(OneByteVector(c"0x1".as_ptr())));
        rt::check!(_cmp, V8_Fatal, c"1.0 == HexStringToDouble(base::OneByteVector(\"0x1\"))");
        let _cmp = CmpEQImpl_f64_f64(16.0, HexStringToDouble(OneByteVector(c"0x10".as_ptr())));
        rt::check!(_cmp, V8_Fatal, c"16.0 == HexStringToDouble(base::OneByteVector(\"0x10\"))");
        let _cmp = CmpEQImpl_f64_f64(255.0, HexStringToDouble(OneByteVector(c"0xFF".as_ptr())));
        rt::check!(_cmp, V8_Fatal, c"255.0 == HexStringToDouble(base::OneByteVector(\"0xFF\"))");
        let _cmp = CmpEQImpl_f64_f64(175.0, HexStringToDouble(OneByteVector(c"0xAF".as_ptr())));
        rt::check!(_cmp, V8_Fatal, c"175.0 == HexStringToDouble(base::OneByteVector(\"0xAF\"))");
    }
}

pub static ConversionsTest_Hex_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ConversionsTest_Hex_Test_test_info_() {
    *ConversionsTest_Hex_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_dd3b);
        string::ctor_0(t_1.p(), c"ConversionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Hex".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    40,
                );
                t_2.live()
            },
            GetTypeId_ConversionsTest(),
            SuiteApiResolver::<ConversionsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                40,
            ),
            SuiteApiResolver::<ConversionsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                40,
            ),
            unique_ptr_dd3b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ConversionsTest_Hex_Test>>(TestFactoryImpl::<
                    ConversionsTest_Hex_Test,
                >::internal_new_01ffd(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConversionsTest_Hex_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ConversionsTest::dtor(this as *mut ConversionsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionsTest_Octal_Test {
    pub base: ConversionsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionsTest_Octal_Test_vtable {
    pub destroy: unsafe fn(*mut ConversionsTest_Octal_Test),
    pub delete: unsafe fn(*mut ConversionsTest_Octal_Test),
    pub SetUp: unsafe fn(*mut ConversionsTest_Octal_Test),
    pub TearDown: unsafe fn(*mut ConversionsTest_Octal_Test),
    pub TestBody: unsafe fn(*mut ConversionsTest_Octal_Test),
    pub Setup: unsafe fn(*mut ConversionsTest_Octal_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConversionsTest_Octal_Test_VTABLE: rt::Const<(rt::VTable<ConversionsTest_Octal_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConversionsTest_Octal_Test_vtable {
            destroy: ConversionsTest_Octal_Test::dtor,
            delete: |p0| unsafe {
                ConversionsTest_Octal_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: ConversionsTest_Octal_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl ConversionsTest_Octal_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ConversionsTest::ctor(this as *mut ConversionsTest);
        *(this as *mut *const rt::Table) = &raw const ConversionsTest_Octal_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _cmp = CmpEQImpl_f64_f64(0.0, StringToDouble(c"0o0".as_ptr(), ALLOW_NON_DECIMAL_PREFIX, 0.0));
        rt::check!(_cmp, V8_Fatal, c"0.0 == StringToDouble(\"0o0\", ALLOW_NON_DECIMAL_PREFIX)");
        let _cmp = CmpEQImpl_f64_f64(0.0, StringToDouble(c"0O0".as_ptr(), ALLOW_NON_DECIMAL_PREFIX, 0.0));
        rt::check!(_cmp, V8_Fatal, c"0.0 == StringToDouble(\"0O0\", ALLOW_NON_DECIMAL_PREFIX)");
        let _cmp = CmpEQImpl_f64_f64(1.0, StringToDouble(c"0o1".as_ptr(), ALLOW_NON_DECIMAL_PREFIX, 0.0));
        rt::check!(_cmp, V8_Fatal, c"1.0 == StringToDouble(\"0o1\", ALLOW_NON_DECIMAL_PREFIX)");
        let _cmp = CmpEQImpl_f64_f64(7.0, StringToDouble(c"0o7".as_ptr(), ALLOW_NON_DECIMAL_PREFIX, 0.0));
        rt::check!(_cmp, V8_Fatal, c"7.0 == StringToDouble(\"0o7\", ALLOW_NON_DECIMAL_PREFIX)");
        let _cmp = CmpEQImpl_f64_f64(8.0, StringToDouble(c"0o10".as_ptr(), ALLOW_NON_DECIMAL_PREFIX, 0.0));
        rt::check!(_cmp, V8_Fatal, c"8.0 == StringToDouble(\"0o10\", ALLOW_NON_DECIMAL_PREFIX)");
        let _cmp = CmpEQImpl_f64_f64(63.0, StringToDouble(c"0o77".as_ptr(), ALLOW_NON_DECIMAL_PREFIX, 0.0));
        rt::check!(_cmp, V8_Fatal, c"63.0 == StringToDouble(\"0o77\", ALLOW_NON_DECIMAL_PREFIX)");
        let _cmp = CmpEQImpl_f64_f64(0.0, OctalStringToDouble(OneByteVector(c"0o0".as_ptr())));
        rt::check!(_cmp, V8_Fatal, c"0.0 == OctalStringToDouble(base::OneByteVector(\"0o0\"))");
        let _cmp = CmpEQImpl_f64_f64(0.0, OctalStringToDouble(OneByteVector(c"0O0".as_ptr())));
        rt::check!(_cmp, V8_Fatal, c"0.0 == OctalStringToDouble(base::OneByteVector(\"0O0\"))");
        let _cmp = CmpEQImpl_f64_f64(1.0, OctalStringToDouble(OneByteVector(c"0o1".as_ptr())));
        rt::check!(_cmp, V8_Fatal, c"1.0 == OctalStringToDouble(base::OneByteVector(\"0o1\"))");
        let _cmp = CmpEQImpl_f64_f64(7.0, OctalStringToDouble(OneByteVector(c"0o7".as_ptr())));
        rt::check!(_cmp, V8_Fatal, c"7.0 == OctalStringToDouble(base::OneByteVector(\"0o7\"))");
        let _cmp = CmpEQImpl_f64_f64(8.0, OctalStringToDouble(OneByteVector(c"0o10".as_ptr())));
        rt::check!(_cmp, V8_Fatal, c"8.0 == OctalStringToDouble(base::OneByteVector(\"0o10\"))");
        let _cmp = CmpEQImpl_f64_f64(63.0, OctalStringToDouble(OneByteVector(c"0o77".as_ptr())));
        rt::check!(_cmp, V8_Fatal, c"63.0 == OctalStringToDouble(base::OneByteVector(\"0o77\"))");
        let x: f64 = 1073741824.0; // Power of 2, no rounding errors.
        let _cmp = CmpEQImpl_f64_f64(
            x * x * x * x * x,
            OctalStringToDouble(OneByteVector(c"0o0100000000000000000000000000000000000000000000000000".as_ptr())),
        );
        rt::check!(_cmp, V8_Fatal, c"x * x * x * x * x == OctalStringToDouble(base::OneByteVector(\"0o01\" \"0000000000\" \"0000000000\" \"0000000000\" \"0000000000\" \"0000000000\"))");
    }
}

pub static ConversionsTest_Octal_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ConversionsTest_Octal_Test_test_info_() {
    *ConversionsTest_Octal_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b7a0);
        string::ctor_0(t_1.p(), c"ConversionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Octal".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    56,
                );
                t_2.live()
            },
            GetTypeId_ConversionsTest(),
            SuiteApiResolver::<ConversionsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                56,
            ),
            SuiteApiResolver::<ConversionsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                56,
            ),
            unique_ptr_b7a0::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ConversionsTest_Octal_Test>>(TestFactoryImpl::<
                    ConversionsTest_Octal_Test,
                >::internal_new_bb0ec(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConversionsTest_Octal_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ConversionsTest::dtor(this as *mut ConversionsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionsTest_ImplicitOctal_Test {
    pub base: ConversionsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionsTest_ImplicitOctal_Test_vtable {
    pub destroy: unsafe fn(*mut ConversionsTest_ImplicitOctal_Test),
    pub delete: unsafe fn(*mut ConversionsTest_ImplicitOctal_Test),
    pub SetUp: unsafe fn(*mut ConversionsTest_ImplicitOctal_Test),
    pub TearDown: unsafe fn(*mut ConversionsTest_ImplicitOctal_Test),
    pub TestBody: unsafe fn(*mut ConversionsTest_ImplicitOctal_Test),
    pub Setup: unsafe fn(*mut ConversionsTest_ImplicitOctal_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConversionsTest_ImplicitOctal_Test_VTABLE: rt::Const<(
    rt::VTable<ConversionsTest_ImplicitOctal_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConversionsTest_ImplicitOctal_Test_vtable {
        destroy: ConversionsTest_ImplicitOctal_Test::dtor,
        delete: |p0| unsafe {
            ConversionsTest_ImplicitOctal_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ConversionsTest_ImplicitOctal_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ConversionsTest_ImplicitOctal_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ConversionsTest::ctor(this as *mut ConversionsTest);
        *(this as *mut *const rt::Table) =
            &raw const ConversionsTest_ImplicitOctal_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _cmp = CmpEQImpl_f64_f64(0.0, ImplicitOctalStringToDouble(OneByteVector(c"0".as_ptr())));
        rt::check!(_cmp, V8_Fatal, c"0.0 == ImplicitOctalStringToDouble(base::OneByteVector(\"0\"))");
        let _cmp = CmpEQImpl_f64_f64(0.0, ImplicitOctalStringToDouble(OneByteVector(c"00".as_ptr())));
        rt::check!(_cmp, V8_Fatal, c"0.0 == ImplicitOctalStringToDouble(base::OneByteVector(\"00\"))");
        let _cmp = CmpEQImpl_f64_f64(1.0, ImplicitOctalStringToDouble(OneByteVector(c"01".as_ptr())));
        rt::check!(_cmp, V8_Fatal, c"1.0 == ImplicitOctalStringToDouble(base::OneByteVector(\"01\"))");
        let _cmp = CmpEQImpl_f64_f64(7.0, ImplicitOctalStringToDouble(OneByteVector(c"07".as_ptr())));
        rt::check!(_cmp, V8_Fatal, c"7.0 == ImplicitOctalStringToDouble(base::OneByteVector(\"07\"))");
        let _cmp = CmpEQImpl_f64_f64(8.0, ImplicitOctalStringToDouble(OneByteVector(c"010".as_ptr())));
        rt::check!(_cmp, V8_Fatal, c"8.0 == ImplicitOctalStringToDouble(base::OneByteVector(\"010\"))");
        let _cmp = CmpEQImpl_f64_f64(63.0, ImplicitOctalStringToDouble(OneByteVector(c"077".as_ptr())));
        rt::check!(_cmp, V8_Fatal, c"63.0 == ImplicitOctalStringToDouble(base::OneByteVector(\"077\"))");
        let _cmp = CmpEQImpl_f64_f64(0.0, StringToDouble(c"0".as_ptr(), ALLOW_NON_DECIMAL_PREFIX, 0.0));
        rt::check!(_cmp, V8_Fatal, c"0.0 == StringToDouble(\"0\", ALLOW_NON_DECIMAL_PREFIX)");
        let _cmp = CmpEQImpl_f64_f64(0.0, StringToDouble(c"00".as_ptr(), ALLOW_NON_DECIMAL_PREFIX, 0.0));
        rt::check!(_cmp, V8_Fatal, c"0.0 == StringToDouble(\"00\", ALLOW_NON_DECIMAL_PREFIX)");
        let _cmp = CmpEQImpl_f64_f64(1.0, StringToDouble(c"01".as_ptr(), ALLOW_NON_DECIMAL_PREFIX, 0.0));
        rt::check!(_cmp, V8_Fatal, c"1.0 == StringToDouble(\"01\", ALLOW_NON_DECIMAL_PREFIX)");
        let _cmp = CmpEQImpl_f64_f64(7.0, StringToDouble(c"07".as_ptr(), ALLOW_NON_DECIMAL_PREFIX, 0.0));
        rt::check!(_cmp, V8_Fatal, c"7.0 == StringToDouble(\"07\", ALLOW_NON_DECIMAL_PREFIX)");
        let _cmp = CmpEQImpl_f64_f64(10.0, StringToDouble(c"010".as_ptr(), ALLOW_NON_DECIMAL_PREFIX, 0.0));
        rt::check!(_cmp, V8_Fatal, c"10.0 == StringToDouble(\"010\", ALLOW_NON_DECIMAL_PREFIX)");
        let _cmp = CmpEQImpl_f64_f64(77.0, StringToDouble(c"077".as_ptr(), ALLOW_NON_DECIMAL_PREFIX, 0.0));
        rt::check!(_cmp, V8_Fatal, c"77.0 == StringToDouble(\"077\", ALLOW_NON_DECIMAL_PREFIX)");
        let x: f64 = 1073741824.0; // Power of 2, no rounding errors.
        let _cmp = CmpEQImpl_f64_f64(
            x * x * x * x * x,
            ImplicitOctalStringToDouble(OneByteVector(
                c"0100000000000000000000000000000000000000000000000000".as_ptr(),
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"x * x * x * x * x == ImplicitOctalStringToDouble(base::OneByteVector(\"01\" \"0000000000\" \"0000000000\" \"0000000000\" \"0000000000\" \"0000000000\"))");
    }
}

pub static ConversionsTest_ImplicitOctal_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ConversionsTest_ImplicitOctal_Test_test_info_() {
    *ConversionsTest_ImplicitOctal_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_822d);
        string::ctor_0(t_1.p(), c"ConversionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ImplicitOctal".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    81,
                );
                t_2.live()
            },
            GetTypeId_ConversionsTest(),
            SuiteApiResolver::<ConversionsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                81,
            ),
            SuiteApiResolver::<ConversionsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                81,
            ),
            unique_ptr_822d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ConversionsTest_ImplicitOctal_Test>>(TestFactoryImpl::<
                    ConversionsTest_ImplicitOctal_Test,
                >::internal_new_929ef(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConversionsTest_ImplicitOctal_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ConversionsTest::dtor(this as *mut ConversionsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionsTest_Binary_Test {
    pub base: ConversionsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionsTest_Binary_Test_vtable {
    pub destroy: unsafe fn(*mut ConversionsTest_Binary_Test),
    pub delete: unsafe fn(*mut ConversionsTest_Binary_Test),
    pub SetUp: unsafe fn(*mut ConversionsTest_Binary_Test),
    pub TearDown: unsafe fn(*mut ConversionsTest_Binary_Test),
    pub TestBody: unsafe fn(*mut ConversionsTest_Binary_Test),
    pub Setup: unsafe fn(*mut ConversionsTest_Binary_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConversionsTest_Binary_Test_VTABLE: rt::Const<(rt::VTable<ConversionsTest_Binary_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConversionsTest_Binary_Test_vtable {
            destroy: ConversionsTest_Binary_Test::dtor,
            delete: |p0| unsafe {
                ConversionsTest_Binary_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: ConversionsTest_Binary_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl ConversionsTest_Binary_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ConversionsTest::ctor(this as *mut ConversionsTest);
        *(this as *mut *const rt::Table) = &raw const ConversionsTest_Binary_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _cmp = CmpEQImpl_f64_f64(0.0, StringToDouble(c"0b0".as_ptr(), ALLOW_NON_DECIMAL_PREFIX, 0.0));
        rt::check!(_cmp, V8_Fatal, c"0.0 == StringToDouble(\"0b0\", ALLOW_NON_DECIMAL_PREFIX)");
        let _cmp = CmpEQImpl_f64_f64(0.0, StringToDouble(c"0B0".as_ptr(), ALLOW_NON_DECIMAL_PREFIX, 0.0));
        rt::check!(_cmp, V8_Fatal, c"0.0 == StringToDouble(\"0B0\", ALLOW_NON_DECIMAL_PREFIX)");
        let _cmp = CmpEQImpl_f64_f64(1.0, StringToDouble(c"0b1".as_ptr(), ALLOW_NON_DECIMAL_PREFIX, 0.0));
        rt::check!(_cmp, V8_Fatal, c"1.0 == StringToDouble(\"0b1\", ALLOW_NON_DECIMAL_PREFIX)");
        let _cmp = CmpEQImpl_f64_f64(2.0, StringToDouble(c"0b10".as_ptr(), ALLOW_NON_DECIMAL_PREFIX, 0.0));
        rt::check!(_cmp, V8_Fatal, c"2.0 == StringToDouble(\"0b10\", ALLOW_NON_DECIMAL_PREFIX)");
        let _cmp = CmpEQImpl_f64_f64(3.0, StringToDouble(c"0b11".as_ptr(), ALLOW_NON_DECIMAL_PREFIX, 0.0));
        rt::check!(_cmp, V8_Fatal, c"3.0 == StringToDouble(\"0b11\", ALLOW_NON_DECIMAL_PREFIX)");
        let _cmp = CmpEQImpl_f64_f64(0.0, BinaryStringToDouble(OneByteVector(c"0b0".as_ptr())));
        rt::check!(_cmp, V8_Fatal, c"0.0 == BinaryStringToDouble(base::OneByteVector(\"0b0\"))");
        let _cmp = CmpEQImpl_f64_f64(0.0, BinaryStringToDouble(OneByteVector(c"0B0".as_ptr())));
        rt::check!(_cmp, V8_Fatal, c"0.0 == BinaryStringToDouble(base::OneByteVector(\"0B0\"))");
        let _cmp = CmpEQImpl_f64_f64(1.0, BinaryStringToDouble(OneByteVector(c"0b1".as_ptr())));
        rt::check!(_cmp, V8_Fatal, c"1.0 == BinaryStringToDouble(base::OneByteVector(\"0b1\"))");
        let _cmp = CmpEQImpl_f64_f64(2.0, BinaryStringToDouble(OneByteVector(c"0b10".as_ptr())));
        rt::check!(_cmp, V8_Fatal, c"2.0 == BinaryStringToDouble(base::OneByteVector(\"0b10\"))");
        let _cmp = CmpEQImpl_f64_f64(3.0, BinaryStringToDouble(OneByteVector(c"0b11".as_ptr())));
        rt::check!(_cmp, V8_Fatal, c"3.0 == BinaryStringToDouble(base::OneByteVector(\"0b11\"))");
    }
}

pub static ConversionsTest_Binary_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ConversionsTest_Binary_Test_test_info_() {
    *ConversionsTest_Binary_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b25f);
        string::ctor_0(t_1.p(), c"ConversionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Binary".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    106,
                );
                t_2.live()
            },
            GetTypeId_ConversionsTest(),
            SuiteApiResolver::<ConversionsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                106,
            ),
            SuiteApiResolver::<ConversionsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                106,
            ),
            unique_ptr_b25f::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ConversionsTest_Binary_Test>>(TestFactoryImpl::<
                    ConversionsTest_Binary_Test,
                >::internal_new_35f97(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConversionsTest_Binary_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ConversionsTest::dtor(this as *mut ConversionsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionsTest_MalformedOctal_Test {
    pub base: ConversionsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionsTest_MalformedOctal_Test_vtable {
    pub destroy: unsafe fn(*mut ConversionsTest_MalformedOctal_Test),
    pub delete: unsafe fn(*mut ConversionsTest_MalformedOctal_Test),
    pub SetUp: unsafe fn(*mut ConversionsTest_MalformedOctal_Test),
    pub TearDown: unsafe fn(*mut ConversionsTest_MalformedOctal_Test),
    pub TestBody: unsafe fn(*mut ConversionsTest_MalformedOctal_Test),
    pub Setup: unsafe fn(*mut ConversionsTest_MalformedOctal_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConversionsTest_MalformedOctal_Test_VTABLE: rt::Const<(
    rt::VTable<ConversionsTest_MalformedOctal_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConversionsTest_MalformedOctal_Test_vtable {
        destroy: ConversionsTest_MalformedOctal_Test::dtor,
        delete: |p0| unsafe {
            ConversionsTest_MalformedOctal_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ConversionsTest_MalformedOctal_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ConversionsTest_MalformedOctal_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ConversionsTest::ctor(this as *mut ConversionsTest);
        *(this as *mut *const rt::Table) =
            &raw const ConversionsTest_MalformedOctal_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _cmp = CmpEQImpl_f64_f64(8.0, StringToDouble(c"08".as_ptr(), ALLOW_NON_DECIMAL_PREFIX, 0.0));
        rt::check!(_cmp, V8_Fatal, c"8.0 == StringToDouble(\"08\", ALLOW_NON_DECIMAL_PREFIX)");
        let _cmp = CmpEQImpl_f64_f64(81.0, StringToDouble(c"081".as_ptr(), ALLOW_NON_DECIMAL_PREFIX, 0.0));
        rt::check!(_cmp, V8_Fatal, c"81.0 == StringToDouble(\"081\", ALLOW_NON_DECIMAL_PREFIX)");
        let _cmp = CmpEQImpl_f64_f64(78.0, StringToDouble(c"078".as_ptr(), ALLOW_NON_DECIMAL_PREFIX, 0.0));
        rt::check!(_cmp, V8_Fatal, c"78.0 == StringToDouble(\"078\", ALLOW_NON_DECIMAL_PREFIX)");
        let _cmp = CmpEQImpl_f64_f64(7.7, StringToDouble(c"07.7".as_ptr(), ALLOW_NON_DECIMAL_PREFIX, 0.0));
        rt::check!(_cmp, V8_Fatal, c"7.7 == StringToDouble(\"07.7\", ALLOW_NON_DECIMAL_PREFIX)");
        let _cmp = CmpEQImpl_f64_f64(7.8, StringToDouble(c"07.8".as_ptr(), ALLOW_NON_DECIMAL_PREFIX, 0.0));
        rt::check!(_cmp, V8_Fatal, c"7.8 == StringToDouble(\"07.8\", ALLOW_NON_DECIMAL_PREFIX)");
        let _cmp = CmpEQImpl_f64_f64(7e8, StringToDouble(c"07e8".as_ptr(), ALLOW_NON_DECIMAL_PREFIX, 0.0));
        rt::check!(_cmp, V8_Fatal, c"7e8 == StringToDouble(\"07e8\", ALLOW_NON_DECIMAL_PREFIX)");
        let _cmp = CmpEQImpl_f64_f64(7e7, StringToDouble(c"07e7".as_ptr(), ALLOW_NON_DECIMAL_PREFIX, 0.0));
        rt::check!(_cmp, V8_Fatal, c"7e7 == StringToDouble(\"07e7\", ALLOW_NON_DECIMAL_PREFIX)");
        let _cmp = CmpEQImpl_f64_f64(8.7, StringToDouble(c"08.7".as_ptr(), ALLOW_NON_DECIMAL_PREFIX, 0.0));
        rt::check!(_cmp, V8_Fatal, c"8.7 == StringToDouble(\"08.7\", ALLOW_NON_DECIMAL_PREFIX)");
        let _cmp = CmpEQImpl_f64_f64(8e7, StringToDouble(c"08e7".as_ptr(), ALLOW_NON_DECIMAL_PREFIX, 0.0));
        rt::check!(_cmp, V8_Fatal, c"8e7 == StringToDouble(\"08e7\", ALLOW_NON_DECIMAL_PREFIX)");
        let _cmp = CmpEQImpl_f64_f64(0.001, StringToDouble(c"0.001".as_ptr(), ALLOW_NON_DECIMAL_PREFIX, 0.0));
        rt::check!(_cmp, V8_Fatal, c"0.001 == StringToDouble(\"0.001\", ALLOW_NON_DECIMAL_PREFIX)");
        let _cmp = CmpEQImpl_f64_f64(0.713, StringToDouble(c"0.713".as_ptr(), ALLOW_NON_DECIMAL_PREFIX, 0.0));
        rt::check!(_cmp, V8_Fatal, c"0.713 == StringToDouble(\"0.713\", ALLOW_NON_DECIMAL_PREFIX)");
    }
}

pub static ConversionsTest_MalformedOctal_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ConversionsTest_MalformedOctal_Test_test_info_() {
    *ConversionsTest_MalformedOctal_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f2c6);
        string::ctor_0(t_1.p(), c"ConversionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MalformedOctal".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    120,
                );
                t_2.live()
            },
            GetTypeId_ConversionsTest(),
            SuiteApiResolver::<ConversionsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                120,
            ),
            SuiteApiResolver::<ConversionsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                120,
            ),
            unique_ptr_f2c6::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<ConversionsTest_MalformedOctal_Test>>(TestFactoryImpl::<
                        ConversionsTest_MalformedOctal_Test,
                    >::internal_new_a5738(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConversionsTest_MalformedOctal_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ConversionsTest::dtor(this as *mut ConversionsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionsTest_TrailingJunk_Test {
    pub base: ConversionsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionsTest_TrailingJunk_Test_vtable {
    pub destroy: unsafe fn(*mut ConversionsTest_TrailingJunk_Test),
    pub delete: unsafe fn(*mut ConversionsTest_TrailingJunk_Test),
    pub SetUp: unsafe fn(*mut ConversionsTest_TrailingJunk_Test),
    pub TearDown: unsafe fn(*mut ConversionsTest_TrailingJunk_Test),
    pub TestBody: unsafe fn(*mut ConversionsTest_TrailingJunk_Test),
    pub Setup: unsafe fn(*mut ConversionsTest_TrailingJunk_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConversionsTest_TrailingJunk_Test_VTABLE: rt::Const<
    (rt::VTable<ConversionsTest_TrailingJunk_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConversionsTest_TrailingJunk_Test_vtable {
        destroy: ConversionsTest_TrailingJunk_Test::dtor,
        delete: |p0| unsafe {
            ConversionsTest_TrailingJunk_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ConversionsTest_TrailingJunk_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ConversionsTest_TrailingJunk_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ConversionsTest::ctor(this as *mut ConversionsTest);
        *(this as *mut *const rt::Table) =
            &raw const ConversionsTest_TrailingJunk_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _cmp = CmpEQImpl_f64_f64(8.0, StringToDouble(c"8q".as_ptr(), ALLOW_TRAILING_JUNK, 0.0));
        rt::check!(_cmp, V8_Fatal, c"8.0 == StringToDouble(\"8q\", ALLOW_TRAILING_JUNK)");
        let _cmp = CmpEQImpl_f64_f64(10.0, StringToDouble(c"10e".as_ptr(), ALLOW_TRAILING_JUNK, 0.0));
        rt::check!(_cmp, V8_Fatal, c"10.0 == StringToDouble(\"10e\", ALLOW_TRAILING_JUNK)");
        let _cmp = CmpEQImpl_f64_f64(10.0, StringToDouble(c"10e-".as_ptr(), ALLOW_TRAILING_JUNK, 0.0));
        rt::check!(_cmp, V8_Fatal, c"10.0 == StringToDouble(\"10e-\", ALLOW_TRAILING_JUNK)");
    }
}

pub static ConversionsTest_TrailingJunk_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ConversionsTest_TrailingJunk_Test_test_info_() {
    *ConversionsTest_TrailingJunk_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a2eb);
        string::ctor_0(t_1.p(), c"ConversionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TrailingJunk".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    137,
                );
                t_2.live()
            },
            GetTypeId_ConversionsTest(),
            SuiteApiResolver::<ConversionsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                137,
            ),
            SuiteApiResolver::<ConversionsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                137,
            ),
            unique_ptr_a2eb::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ConversionsTest_TrailingJunk_Test>>(TestFactoryImpl::<
                    ConversionsTest_TrailingJunk_Test,
                >::internal_new_b4108(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConversionsTest_TrailingJunk_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ConversionsTest::dtor(this as *mut ConversionsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionsTest_NonStrDecimalLiteral_Test {
    pub base: ConversionsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionsTest_NonStrDecimalLiteral_Test_vtable {
    pub destroy: unsafe fn(*mut ConversionsTest_NonStrDecimalLiteral_Test),
    pub delete: unsafe fn(*mut ConversionsTest_NonStrDecimalLiteral_Test),
    pub SetUp: unsafe fn(*mut ConversionsTest_NonStrDecimalLiteral_Test),
    pub TearDown: unsafe fn(*mut ConversionsTest_NonStrDecimalLiteral_Test),
    pub TestBody: unsafe fn(*mut ConversionsTest_NonStrDecimalLiteral_Test),
    pub Setup: unsafe fn(*mut ConversionsTest_NonStrDecimalLiteral_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConversionsTest_NonStrDecimalLiteral_Test_VTABLE: rt::Const<(
    rt::VTable<ConversionsTest_NonStrDecimalLiteral_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConversionsTest_NonStrDecimalLiteral_Test_vtable {
        destroy: ConversionsTest_NonStrDecimalLiteral_Test::dtor,
        delete: |p0| unsafe {
            ConversionsTest_NonStrDecimalLiteral_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ConversionsTest_NonStrDecimalLiteral_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ConversionsTest_NonStrDecimalLiteral_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ConversionsTest::ctor(this as *mut ConversionsTest);
        *(this as *mut *const rt::Table) =
            &raw const ConversionsTest_NonStrDecimalLiteral_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::check!(
            isnan_f64(StringToDouble(c" ".as_ptr(), NO_CONVERSION_FLAG, f64::NAN)),
            V8_Fatal,
            c"std::isnan(StringToDouble(\" \", NO_CONVERSION_FLAG, std::numeric_limits<double>::quiet_NaN()))"
        );
        rt::check!(
            isnan_f64(StringToDouble(rt::EMPTY.as_ptr(), NO_CONVERSION_FLAG, f64::NAN)),
            V8_Fatal,
            c"std::isnan(StringToDouble(\"\", NO_CONVERSION_FLAG, std::numeric_limits<double>::quiet_NaN()))"
        );
        rt::check!(
            isnan_f64(StringToDouble(c" ".as_ptr(), NO_CONVERSION_FLAG, f64::NAN)),
            V8_Fatal,
            c"std::isnan(StringToDouble(\" \", NO_CONVERSION_FLAG, std::numeric_limits<double>::quiet_NaN()))"
        );
        let _cmp = CmpEQImpl_f64_f64(0.0, StringToDouble(rt::EMPTY.as_ptr(), NO_CONVERSION_FLAG, 0.0));
        rt::check!(_cmp, V8_Fatal, c"0.0 == StringToDouble(\"\", NO_CONVERSION_FLAG)");
        let _cmp = CmpEQImpl_f64_f64(0.0, StringToDouble(c" ".as_ptr(), NO_CONVERSION_FLAG, 0.0));
        rt::check!(_cmp, V8_Fatal, c"0.0 == StringToDouble(\" \", NO_CONVERSION_FLAG)");
    }
}

pub static ConversionsTest_NonStrDecimalLiteral_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ConversionsTest_NonStrDecimalLiteral_Test_test_info_() {
    *ConversionsTest_NonStrDecimalLiteral_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_cae3);
            string::ctor_0(t_1.p(), c"ConversionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"NonStrDecimalLiteral".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        143,
                    );
                    t_2.live()
                },
                GetTypeId_ConversionsTest(),
                SuiteApiResolver::<ConversionsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                    143,
                ),
                SuiteApiResolver::<ConversionsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                    143,
                ),
                unique_ptr_cae3::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<ConversionsTest_NonStrDecimalLiteral_Test>>(
                        TestFactoryImpl::<ConversionsTest_NonStrDecimalLiteral_Test>::internal_new_558b4(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl ConversionsTest_NonStrDecimalLiteral_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ConversionsTest::dtor(this as *mut ConversionsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionsTest_IntegerStrLiteral_Test {
    pub base: ConversionsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionsTest_IntegerStrLiteral_Test_vtable {
    pub destroy: unsafe fn(*mut ConversionsTest_IntegerStrLiteral_Test),
    pub delete: unsafe fn(*mut ConversionsTest_IntegerStrLiteral_Test),
    pub SetUp: unsafe fn(*mut ConversionsTest_IntegerStrLiteral_Test),
    pub TearDown: unsafe fn(*mut ConversionsTest_IntegerStrLiteral_Test),
    pub TestBody: unsafe fn(*mut ConversionsTest_IntegerStrLiteral_Test),
    pub Setup: unsafe fn(*mut ConversionsTest_IntegerStrLiteral_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConversionsTest_IntegerStrLiteral_Test_VTABLE: rt::Const<(
    rt::VTable<ConversionsTest_IntegerStrLiteral_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConversionsTest_IntegerStrLiteral_Test_vtable {
        destroy: ConversionsTest_IntegerStrLiteral_Test::dtor,
        delete: |p0| unsafe {
            ConversionsTest_IntegerStrLiteral_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ConversionsTest_IntegerStrLiteral_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ConversionsTest_IntegerStrLiteral_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ConversionsTest::ctor(this as *mut ConversionsTest);
        *(this as *mut *const rt::Table) =
            &raw const ConversionsTest_IntegerStrLiteral_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _cmp = CmpEQImpl_f64_f64(0.0, StringToDouble(c"0.0".as_ptr(), NO_CONVERSION_FLAG, 0.0));
        rt::check!(_cmp, V8_Fatal, c"0.0 == StringToDouble(\"0.0\", NO_CONVERSION_FLAG)");
        let _cmp = CmpEQImpl_f64_f64(0.0, StringToDouble(c"0".as_ptr(), NO_CONVERSION_FLAG, 0.0));
        rt::check!(_cmp, V8_Fatal, c"0.0 == StringToDouble(\"0\", NO_CONVERSION_FLAG)");
        let _cmp = CmpEQImpl_f64_f64(0.0, StringToDouble(c"00".as_ptr(), NO_CONVERSION_FLAG, 0.0));
        rt::check!(_cmp, V8_Fatal, c"0.0 == StringToDouble(\"00\", NO_CONVERSION_FLAG)");
        let _cmp = CmpEQImpl_f64_f64(0.0, StringToDouble(c"000".as_ptr(), NO_CONVERSION_FLAG, 0.0));
        rt::check!(_cmp, V8_Fatal, c"0.0 == StringToDouble(\"000\", NO_CONVERSION_FLAG)");
        let _cmp = CmpEQImpl_f64_f64(1.0, StringToDouble(c"1".as_ptr(), NO_CONVERSION_FLAG, 0.0));
        rt::check!(_cmp, V8_Fatal, c"1.0 == StringToDouble(\"1\", NO_CONVERSION_FLAG)");
        let _cmp = CmpEQImpl_f64_f64(-1.0, StringToDouble(c"-1".as_ptr(), NO_CONVERSION_FLAG, 0.0));
        rt::check!(_cmp, V8_Fatal, c"-1.0 == StringToDouble(\"-1\", NO_CONVERSION_FLAG)");
        let _cmp = CmpEQImpl_f64_f64(-1.0, StringToDouble(c"  -1  ".as_ptr(), NO_CONVERSION_FLAG, 0.0));
        rt::check!(_cmp, V8_Fatal, c"-1.0 == StringToDouble(\"  -1  \", NO_CONVERSION_FLAG)");
        let _cmp = CmpEQImpl_f64_f64(1.0, StringToDouble(c"  +1  ".as_ptr(), NO_CONVERSION_FLAG, 0.0));
        rt::check!(_cmp, V8_Fatal, c"1.0 == StringToDouble(\"  +1  \", NO_CONVERSION_FLAG)");
        rt::check!(
            isnan_f64(StringToDouble(c"  -  1  ".as_ptr(), NO_CONVERSION_FLAG, 0.0)),
            V8_Fatal,
            c"std::isnan(StringToDouble(\"  -  1  \", NO_CONVERSION_FLAG))"
        );
        rt::check!(
            isnan_f64(StringToDouble(c"  +  1  ".as_ptr(), NO_CONVERSION_FLAG, 0.0)),
            V8_Fatal,
            c"std::isnan(StringToDouble(\"  +  1  \", NO_CONVERSION_FLAG))"
        );
        let _cmp = CmpEQImpl_f64_f64(0.0, StringToDouble(c"0e0".as_ptr(), ALLOW_NON_DECIMAL_PREFIX, 0.0));
        rt::check!(_cmp, V8_Fatal, c"0.0 == StringToDouble(\"0e0\", ALLOW_NON_DECIMAL_PREFIX)");
        let _cmp = CmpEQImpl_f64_f64(0.0, StringToDouble(c"0e1".as_ptr(), ALLOW_NON_DECIMAL_PREFIX, 0.0));
        rt::check!(_cmp, V8_Fatal, c"0.0 == StringToDouble(\"0e1\", ALLOW_NON_DECIMAL_PREFIX)");
        let _cmp = CmpEQImpl_f64_f64(0.0, StringToDouble(c"0e-1".as_ptr(), ALLOW_NON_DECIMAL_PREFIX, 0.0));
        rt::check!(_cmp, V8_Fatal, c"0.0 == StringToDouble(\"0e-1\", ALLOW_NON_DECIMAL_PREFIX)");
        let _cmp = CmpEQImpl_f64_f64(0.0, StringToDouble(c"0e-100000".as_ptr(), ALLOW_NON_DECIMAL_PREFIX, 0.0));
        rt::check!(_cmp, V8_Fatal, c"0.0 == StringToDouble(\"0e-100000\", ALLOW_NON_DECIMAL_PREFIX)");
        let _cmp = CmpEQImpl_f64_f64(0.0, StringToDouble(c"0e+100000".as_ptr(), ALLOW_NON_DECIMAL_PREFIX, 0.0));
        rt::check!(_cmp, V8_Fatal, c"0.0 == StringToDouble(\"0e+100000\", ALLOW_NON_DECIMAL_PREFIX)");
        let _cmp = CmpEQImpl_f64_f64(0.0, StringToDouble(c"0.".as_ptr(), ALLOW_NON_DECIMAL_PREFIX, 0.0));
        rt::check!(_cmp, V8_Fatal, c"0.0 == StringToDouble(\"0.\", ALLOW_NON_DECIMAL_PREFIX)");
    }
}

pub static ConversionsTest_IntegerStrLiteral_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ConversionsTest_IntegerStrLiteral_Test_test_info_() {
    *ConversionsTest_IntegerStrLiteral_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, __Cr_unique_ptr_3bd4_43bd4);
            string::ctor_0(t_1.p(), c"ConversionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"IntegerStrLiteral".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        154,
                    );
                    t_2.live()
                },
                GetTypeId_ConversionsTest(),
                SuiteApiResolver::<ConversionsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                    154,
                ),
                SuiteApiResolver::<ConversionsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                    154,
                ),
                __Cr_unique_ptr_3bd4_43bd4::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<ConversionsTest_IntegerStrLiteral_Test>>(
                        TestFactoryImpl::<ConversionsTest_IntegerStrLiteral_Test>::internal_new_d1d60(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl ConversionsTest_IntegerStrLiteral_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ConversionsTest::dtor(this as *mut ConversionsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionsTest_LongNumberStr_Test {
    pub base: ConversionsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionsTest_LongNumberStr_Test_vtable {
    pub destroy: unsafe fn(*mut ConversionsTest_LongNumberStr_Test),
    pub delete: unsafe fn(*mut ConversionsTest_LongNumberStr_Test),
    pub SetUp: unsafe fn(*mut ConversionsTest_LongNumberStr_Test),
    pub TearDown: unsafe fn(*mut ConversionsTest_LongNumberStr_Test),
    pub TestBody: unsafe fn(*mut ConversionsTest_LongNumberStr_Test),
    pub Setup: unsafe fn(*mut ConversionsTest_LongNumberStr_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConversionsTest_LongNumberStr_Test_VTABLE: rt::Const<(
    rt::VTable<ConversionsTest_LongNumberStr_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConversionsTest_LongNumberStr_Test_vtable {
        destroy: ConversionsTest_LongNumberStr_Test::dtor,
        delete: |p0| unsafe {
            ConversionsTest_LongNumberStr_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ConversionsTest_LongNumberStr_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ConversionsTest_LongNumberStr_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ConversionsTest::ctor(this as *mut ConversionsTest);
        *(this as *mut *const rt::Table) =
            &raw const ConversionsTest_LongNumberStr_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _cmp = CmpEQImpl_f64_f64(1e10, StringToDouble(c"10000000000".as_ptr(), NO_CONVERSION_FLAG, 0.0));
        rt::check!(_cmp, V8_Fatal, c"1e10 == StringToDouble(\"1\" \"0000000000\", NO_CONVERSION_FLAG)");
        let _cmp = CmpEQImpl_f64_f64(1e20, StringToDouble(c"100000000000000000000".as_ptr(), NO_CONVERSION_FLAG, 0.0));
        rt::check!(_cmp, V8_Fatal, c"1e20 == StringToDouble(\"1\" \"0000000000\" \"0000000000\", NO_CONVERSION_FLAG)");
        let _cmp = CmpEQImpl_f64_f64(
            1e60,
            StringToDouble(
                c"1000000000000000000000000000000000000000000000000000000000000".as_ptr(),
                NO_CONVERSION_FLAG,
                0.0,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1e60 == StringToDouble(\"1\" \"0000000000\" \"0000000000\" \"0000000000\" \"0000000000\" \"0000000000\" \"0000000000\", NO_CONVERSION_FLAG)");
        let _cmp = CmpEQImpl_f64_f64(1e-2, StringToDouble(c".01".as_ptr(), NO_CONVERSION_FLAG, 0.0));
        rt::check!(_cmp, V8_Fatal, c"1e-2 == StringToDouble(\".\" \"0\" \"1\", NO_CONVERSION_FLAG)");
        let _cmp = CmpEQImpl_f64_f64(1e-11, StringToDouble(c".00000000001".as_ptr(), NO_CONVERSION_FLAG, 0.0));
        rt::check!(_cmp, V8_Fatal, c"1e-11 == StringToDouble(\".\" \"0000000000\" \"1\", NO_CONVERSION_FLAG)");
        let _cmp =
            CmpEQImpl_f64_f64(1e-21, StringToDouble(c".000000000000000000001".as_ptr(), NO_CONVERSION_FLAG, 0.0));
        rt::check!(
            _cmp,
            V8_Fatal,
            c"1e-21 == StringToDouble(\".\" \"0000000000\" \"0000000000\" \"1\", NO_CONVERSION_FLAG)"
        );
        let _cmp = CmpEQImpl_f64_f64(
            1e-61,
            StringToDouble(
                c".0000000000000000000000000000000000000000000000000000000000001".as_ptr(),
                NO_CONVERSION_FLAG,
                0.0,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1e-61 == StringToDouble(\".\" \"0000000000\" \"0000000000\" \"0000000000\" \"0000000000\" \"0000000000\" \"0000000000\" \"1\", NO_CONVERSION_FLAG)");
        // x = 24414062505131248.0 and y = 24414062505131252.0 are representable in
        // double. Check chat z = (x + y) / 2 is rounded to x...
        let _cmp = CmpEQImpl_f64_f64(
            24414062505131248.0,
            StringToDouble(c"24414062505131250.0".as_ptr(), NO_CONVERSION_FLAG, 0.0),
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"24414062505131248.0 == StringToDouble(\"24414062505131250.0\", NO_CONVERSION_FLAG)"
        );
        // ... and z = (x + y) / 2 + delta is rounded to y.
        let _cmp = CmpEQImpl_f64_f64(
            24414062505131252.0,
            StringToDouble(c"24414062505131250.000000001".as_ptr(), NO_CONVERSION_FLAG, 0.0),
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"24414062505131252.0 == StringToDouble(\"24414062505131250.000000001\", NO_CONVERSION_FLAG)"
        );
    }
}

pub static ConversionsTest_LongNumberStr_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ConversionsTest_LongNumberStr_Test_test_info_() {
    *ConversionsTest_LongNumberStr_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_95a5);
        string::ctor_0(t_1.p(), c"ConversionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LongNumberStr".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    174,
                );
                t_2.live()
            },
            GetTypeId_ConversionsTest(),
            SuiteApiResolver::<ConversionsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                174,
            ),
            SuiteApiResolver::<ConversionsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                174,
            ),
            unique_ptr_95a5::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ConversionsTest_LongNumberStr_Test>>(TestFactoryImpl::<
                    ConversionsTest_LongNumberStr_Test,
                >::internal_new_1bb16(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConversionsTest_LongNumberStr_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ConversionsTest::dtor(this as *mut ConversionsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionsTest_MaximumSignificantDigits_Test {
    pub base: ConversionsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionsTest_MaximumSignificantDigits_Test_vtable {
    pub destroy: unsafe fn(*mut ConversionsTest_MaximumSignificantDigits_Test),
    pub delete: unsafe fn(*mut ConversionsTest_MaximumSignificantDigits_Test),
    pub SetUp: unsafe fn(*mut ConversionsTest_MaximumSignificantDigits_Test),
    pub TearDown: unsafe fn(*mut ConversionsTest_MaximumSignificantDigits_Test),
    pub TestBody: unsafe fn(*mut ConversionsTest_MaximumSignificantDigits_Test),
    pub Setup: unsafe fn(*mut ConversionsTest_MaximumSignificantDigits_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConversionsTest_MaximumSignificantDigits_Test_VTABLE: rt::Const<(
    rt::VTable<ConversionsTest_MaximumSignificantDigits_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConversionsTest_MaximumSignificantDigits_Test_vtable {
        destroy: ConversionsTest_MaximumSignificantDigits_Test::dtor,
        delete: |p0| unsafe {
            ConversionsTest_MaximumSignificantDigits_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ConversionsTest_MaximumSignificantDigits_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ConversionsTest_MaximumSignificantDigits_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ConversionsTest::ctor(this as *mut ConversionsTest);
        *(this as *mut *const rt::Table) =
            &raw const ConversionsTest_MaximumSignificantDigits_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut num: [i8; 808] = const {
            rt::chars(b"4.45014771701440202508199667279499186358524265859260511351695091228726223124931264069530541271189424317838013700808305231545782515453032382772695923684574304409936197089118747150815050941806048037511737832041185193533879641611520514874130831632725201246060231058690536206311752656217652146466431814205051640436322226680064743260560117135282915796422274554896821334728738317548403413978098469341510556195293821919814730032341053661708792231510873354131880491105553390278848567812190177545006298062245710295816371174594568773301103242116891776567137054973871082078224775842509670618916870627821633352993761380751142008862499795052791018709663463944015644907297315659352441231715398102212132212018470035807616260163568645811358486831521563686919762403704226016998291015625000000000000000000000000000000000e-308")
        };
        let _cmp = CmpEQImpl_f64_f64(
            4.4501477170144017780491e-308,
            StringToDouble(&raw mut num as *const i8, NO_CONVERSION_FLAG, 0.0),
        );
        rt::check!(_cmp, V8_Fatal, c"4.4501477170144017780491e-308 == StringToDouble(num, NO_CONVERSION_FLAG)");
        // Changes the result of strtod (at least in glibc implementation).
        num[800] = b'1' as i8;
        let _cmp = CmpEQImpl_f64_f64(
            4.4501477170144022721148e-308,
            StringToDouble(&raw mut num as *const i8, NO_CONVERSION_FLAG, 0.0),
        );
        rt::check!(_cmp, V8_Fatal, c"4.4501477170144022721148e-308 == StringToDouble(num, NO_CONVERSION_FLAG)");
    }
}

pub static ConversionsTest_MaximumSignificantDigits_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ConversionsTest_MaximumSignificantDigits_Test_test_info_() {
    *ConversionsTest_MaximumSignificantDigits_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_97e2_a00e393384cd97e2);
        string::ctor_0(t_1.p(), c"ConversionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MaximumSignificantDigits".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    226,
                );
                t_2.live()
            },
            GetTypeId_ConversionsTest(),
            SuiteApiResolver::<ConversionsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                226,
            ),
            SuiteApiResolver::<ConversionsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                226,
            ),
            __Cr_unique_ptr_97e2_a00e393384cd97e2::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ConversionsTest_MaximumSignificantDigits_Test>>(
                    TestFactoryImpl::<ConversionsTest_MaximumSignificantDigits_Test>::internal_new_58b36(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConversionsTest_MaximumSignificantDigits_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ConversionsTest::dtor(this as *mut ConversionsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionsTest_MinimumExponent_Test {
    pub base: ConversionsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionsTest_MinimumExponent_Test_vtable {
    pub destroy: unsafe fn(*mut ConversionsTest_MinimumExponent_Test),
    pub delete: unsafe fn(*mut ConversionsTest_MinimumExponent_Test),
    pub SetUp: unsafe fn(*mut ConversionsTest_MinimumExponent_Test),
    pub TearDown: unsafe fn(*mut ConversionsTest_MinimumExponent_Test),
    pub TestBody: unsafe fn(*mut ConversionsTest_MinimumExponent_Test),
    pub Setup: unsafe fn(*mut ConversionsTest_MinimumExponent_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConversionsTest_MinimumExponent_Test_VTABLE: rt::Const<(
    rt::VTable<ConversionsTest_MinimumExponent_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConversionsTest_MinimumExponent_Test_vtable {
        destroy: ConversionsTest_MinimumExponent_Test::dtor,
        delete: |p0| unsafe {
            ConversionsTest_MinimumExponent_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ConversionsTest_MinimumExponent_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ConversionsTest_MinimumExponent_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ConversionsTest::ctor(this as *mut ConversionsTest);
        *(this as *mut *const rt::Table) =
            &raw const ConversionsTest_MinimumExponent_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Same test but with different point-position.
        let mut num: [i8; 808] = const {
            rt::chars(b"445014771701440202508199667279499186358524265859260511351695091228726223124931264069530541271189424317838013700808305231545782515453032382772695923684574304409936197089118747150815050941806048037511737832041185193533879641611520514874130831632725201246060231058690536206311752656217652146466431814205051640436322226680064743260560117135282915796422274554896821334728738317548403413978098469341510556195293821919814730032341053661708792231510873354131880491105553390278848567812190177545006298062245710295816371174594568773301103242116891776567137054973871082078224775842509670618916870627821633352993761380751142008862499795052791018709663463944015644907297315659352441231715398102212132212018470035807616260163568645811358486831521563686919762403704226016998291015625000000000000000000000000000000000e-1108")
        };
        let _cmp = CmpEQImpl_f64_f64(
            4.4501477170144017780491e-308,
            StringToDouble(&raw mut num as *const i8, NO_CONVERSION_FLAG, 0.0),
        );
        rt::check!(_cmp, V8_Fatal, c"4.4501477170144017780491e-308 == StringToDouble(num, NO_CONVERSION_FLAG)");
        // Changes the result of strtod (at least in glibc implementation).
        num[800] = b'1' as i8;
        let _cmp = CmpEQImpl_f64_f64(
            4.4501477170144022721148e-308,
            StringToDouble(&raw mut num as *const i8, NO_CONVERSION_FLAG, 0.0),
        );
        rt::check!(_cmp, V8_Fatal, c"4.4501477170144022721148e-308 == StringToDouble(num, NO_CONVERSION_FLAG)");
    }
}

pub static ConversionsTest_MinimumExponent_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ConversionsTest_MinimumExponent_Test_test_info_() {
    *ConversionsTest_MinimumExponent_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1dc6);
        string::ctor_0(t_1.p(), c"ConversionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MinimumExponent".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    252,
                );
                t_2.live()
            },
            GetTypeId_ConversionsTest(),
            SuiteApiResolver::<ConversionsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                252,
            ),
            SuiteApiResolver::<ConversionsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                252,
            ),
            unique_ptr_1dc6::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<ConversionsTest_MinimumExponent_Test>>(TestFactoryImpl::<
                        ConversionsTest_MinimumExponent_Test,
                    >::internal_new_1e631(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConversionsTest_MinimumExponent_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ConversionsTest::dtor(this as *mut ConversionsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionsTest_MaximumExponent_Test {
    pub base: ConversionsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionsTest_MaximumExponent_Test_vtable {
    pub destroy: unsafe fn(*mut ConversionsTest_MaximumExponent_Test),
    pub delete: unsafe fn(*mut ConversionsTest_MaximumExponent_Test),
    pub SetUp: unsafe fn(*mut ConversionsTest_MaximumExponent_Test),
    pub TearDown: unsafe fn(*mut ConversionsTest_MaximumExponent_Test),
    pub TestBody: unsafe fn(*mut ConversionsTest_MaximumExponent_Test),
    pub Setup: unsafe fn(*mut ConversionsTest_MaximumExponent_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConversionsTest_MaximumExponent_Test_VTABLE: rt::Const<(
    rt::VTable<ConversionsTest_MaximumExponent_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConversionsTest_MaximumExponent_Test_vtable {
        destroy: ConversionsTest_MaximumExponent_Test::dtor,
        delete: |p0| unsafe {
            ConversionsTest_MaximumExponent_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ConversionsTest_MaximumExponent_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ConversionsTest_MaximumExponent_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ConversionsTest::ctor(this as *mut ConversionsTest);
        *(this as *mut *const rt::Table) =
            &raw const ConversionsTest_MaximumExponent_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut num: [i8; 9] = const { rt::chars(b"0.16e309") };
        let _cmp = CmpEQImpl_f64_f64(
            1.59999999999999997765e+308,
            StringToDouble(&raw mut num as *const i8, NO_CONVERSION_FLAG, 0.0),
        );
        rt::check!(_cmp, V8_Fatal, c"1.59999999999999997765e+308 == StringToDouble(num, NO_CONVERSION_FLAG)");
    }
}

pub static ConversionsTest_MaximumExponent_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ConversionsTest_MaximumExponent_Test_test_info_() {
    *ConversionsTest_MaximumExponent_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0b39);
        string::ctor_0(t_1.p(), c"ConversionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MaximumExponent".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    279,
                );
                t_2.live()
            },
            GetTypeId_ConversionsTest(),
            SuiteApiResolver::<ConversionsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                279,
            ),
            SuiteApiResolver::<ConversionsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                279,
            ),
            unique_ptr_0b39::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<ConversionsTest_MaximumExponent_Test>>(TestFactoryImpl::<
                        ConversionsTest_MaximumExponent_Test,
                    >::internal_new_54f95(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConversionsTest_MaximumExponent_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ConversionsTest::dtor(this as *mut ConversionsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionsTest_ExponentNumberStr_Test {
    pub base: ConversionsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionsTest_ExponentNumberStr_Test_vtable {
    pub destroy: unsafe fn(*mut ConversionsTest_ExponentNumberStr_Test),
    pub delete: unsafe fn(*mut ConversionsTest_ExponentNumberStr_Test),
    pub SetUp: unsafe fn(*mut ConversionsTest_ExponentNumberStr_Test),
    pub TearDown: unsafe fn(*mut ConversionsTest_ExponentNumberStr_Test),
    pub TestBody: unsafe fn(*mut ConversionsTest_ExponentNumberStr_Test),
    pub Setup: unsafe fn(*mut ConversionsTest_ExponentNumberStr_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConversionsTest_ExponentNumberStr_Test_VTABLE: rt::Const<(
    rt::VTable<ConversionsTest_ExponentNumberStr_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConversionsTest_ExponentNumberStr_Test_vtable {
        destroy: ConversionsTest_ExponentNumberStr_Test::dtor,
        delete: |p0| unsafe {
            ConversionsTest_ExponentNumberStr_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ConversionsTest_ExponentNumberStr_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ConversionsTest_ExponentNumberStr_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ConversionsTest::ctor(this as *mut ConversionsTest);
        *(this as *mut *const rt::Table) =
            &raw const ConversionsTest_ExponentNumberStr_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _cmp = CmpEQImpl_f64_f64(1e1, StringToDouble(c"1e1".as_ptr(), NO_CONVERSION_FLAG, 0.0));
        rt::check!(_cmp, V8_Fatal, c"1e1 == StringToDouble(\"1e1\", NO_CONVERSION_FLAG)");
        let _cmp = CmpEQImpl_f64_f64(1e1, StringToDouble(c"1e+1".as_ptr(), NO_CONVERSION_FLAG, 0.0));
        rt::check!(_cmp, V8_Fatal, c"1e1 == StringToDouble(\"1e+1\", NO_CONVERSION_FLAG)");
        let _cmp = CmpEQImpl_f64_f64(1e-1, StringToDouble(c"1e-1".as_ptr(), NO_CONVERSION_FLAG, 0.0));
        rt::check!(_cmp, V8_Fatal, c"1e-1 == StringToDouble(\"1e-1\", NO_CONVERSION_FLAG)");
        let _cmp = CmpEQImpl_f64_f64(1e100, StringToDouble(c"1e+100".as_ptr(), NO_CONVERSION_FLAG, 0.0));
        rt::check!(_cmp, V8_Fatal, c"1e100 == StringToDouble(\"1e+100\", NO_CONVERSION_FLAG)");
        let _cmp = CmpEQImpl_f64_f64(1e-100, StringToDouble(c"1e-100".as_ptr(), NO_CONVERSION_FLAG, 0.0));
        rt::check!(_cmp, V8_Fatal, c"1e-100 == StringToDouble(\"1e-100\", NO_CONVERSION_FLAG)");
        let _cmp = CmpEQImpl_f64_f64(1e-106, StringToDouble(c".000001e-100".as_ptr(), NO_CONVERSION_FLAG, 0.0));
        rt::check!(_cmp, V8_Fatal, c"1e-106 == StringToDouble(\".000001e-100\", NO_CONVERSION_FLAG)");
    }
}

pub static ConversionsTest_ExponentNumberStr_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ConversionsTest_ExponentNumberStr_Test_test_info_() {
    *ConversionsTest_ExponentNumberStr_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_6105);
            string::ctor_0(t_1.p(), c"ConversionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"ExponentNumberStr".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        286,
                    );
                    t_2.live()
                },
                GetTypeId_ConversionsTest(),
                SuiteApiResolver::<ConversionsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                    286,
                ),
                SuiteApiResolver::<ConversionsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                    286,
                ),
                unique_ptr_6105::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<ConversionsTest_ExponentNumberStr_Test>>(
                        TestFactoryImpl::<ConversionsTest_ExponentNumberStr_Test>::internal_new_19ed3(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl ConversionsTest_ExponentNumberStr_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ConversionsTest::dtor(this as *mut ConversionsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionsTest_BitField_Test {
    pub base: ConversionsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionsTest_BitField_Test_vtable {
    pub destroy: unsafe fn(*mut ConversionsTest_BitField_Test),
    pub delete: unsafe fn(*mut ConversionsTest_BitField_Test),
    pub SetUp: unsafe fn(*mut ConversionsTest_BitField_Test),
    pub TearDown: unsafe fn(*mut ConversionsTest_BitField_Test),
    pub TestBody: unsafe fn(*mut ConversionsTest_BitField_Test),
    pub Setup: unsafe fn(*mut ConversionsTest_BitField_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConversionsTest_BitField_Test_VTABLE: rt::Const<(rt::VTable<ConversionsTest_BitField_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConversionsTest_BitField_Test_vtable {
            destroy: ConversionsTest_BitField_Test::dtor,
            delete: |p0| unsafe {
                ConversionsTest_BitField_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: ConversionsTest_BitField_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl ConversionsTest_BitField_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ConversionsTest::ctor(this as *mut ConversionsTest);
        *(this as *mut *const rt::Table) =
            &raw const ConversionsTest_BitField_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut x: u32 = 0;
        // One bit bit field can hold values 0 and 1.
        rt::check!(
            !BitField_u32_0_1::base_is_valid_u32_68029::<{ BitField_u32_0_1::base_kMax_675ed }>(u32::MAX),
            V8_Fatal,
            c"!OneBit1::is_valid(static_cast<uint32_t>(-1))"
        );
        rt::check!(
            !BitField_u32_7_1::base_is_valid_u32_68029::<{ BitField_u32_7_1::base_kMax_614c4 }>(u32::MAX),
            V8_Fatal,
            c"!OneBit2::is_valid(static_cast<uint32_t>(-1))"
        );
        for i in 0..2u32 {
            rt::check!(
                BitField_u32_0_1::base_is_valid_u32_68029::<{ BitField_u32_0_1::base_kMax_675ed }>(i),
                V8_Fatal,
                c"OneBit1::is_valid(i)"
            );
            x = BitField_u32_0_1::base_encode_u32_83011::<{ BitField_u32_0_1::base_kMax_675ed }, { base_kShift_185f4 }>(
                i,
            );
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                i,
                BitField_u32_0_1::base_decode_u32_f0a0f::<{ BitField_u32_0_1::base_kMask_c9bac }, { base_kShift_185f4 }>(
                    x,
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"i == OneBit1::decode(x)");
            rt::check!(
                BitField_u32_7_1::base_is_valid_u32_68029::<{ BitField_u32_7_1::base_kMax_614c4 }>(i),
                V8_Fatal,
                c"OneBit2::is_valid(i)"
            );
            x = BitField_u32_7_1::base_encode_u32_83011::<{ BitField_u32_7_1::base_kMax_614c4 }, { base_kShift_0b8df }>(
                i,
            );
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                i,
                BitField_u32_7_1::base_decode_u32_f0a0f::<{ BitField_u32_7_1::base_kMask_f0891 }, { base_kShift_0b8df }>(
                    x,
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"i == OneBit2::decode(x)");
        }
        rt::check!(
            !BitField_u32_0_1::base_is_valid_u32_68029::<{ BitField_u32_0_1::base_kMax_675ed }>(2),
            V8_Fatal,
            c"!OneBit1::is_valid(2)"
        );
        rt::check!(
            !BitField_u32_7_1::base_is_valid_u32_68029::<{ BitField_u32_7_1::base_kMax_614c4 }>(2),
            V8_Fatal,
            c"!OneBit2::is_valid(2)"
        );
        // Eight bit bit field can hold values from 0 tp 255.
        rt::check!(
            !BitField_u32_0_8::base_is_valid_u32_68029::<{ BitField_u32_0_8::base_kMax_27315 }>(u32::MAX),
            V8_Fatal,
            c"!EightBit1::is_valid(static_cast<uint32_t>(-1))"
        );
        rt::check!(
            !BitField_u32_13_8::base_is_valid_u32_68029::<{ BitField_u32_13_8::base_kMax_45905 }>(u32::MAX),
            V8_Fatal,
            c"!EightBit2::is_valid(static_cast<uint32_t>(-1))"
        );
        for i in 0..256u32 {
            rt::check!(
                BitField_u32_0_8::base_is_valid_u32_68029::<{ BitField_u32_0_8::base_kMax_27315 }>(i),
                V8_Fatal,
                c"EightBit1::is_valid(i)"
            );
            x = BitField_u32_0_8::base_encode_u32_83011::<{ BitField_u32_0_8::base_kMax_27315 }, { base_kShift_185f4 }>(
                i,
            );
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                i,
                BitField_u32_0_8::base_decode_u32_f0a0f::<{ BitField_u32_0_8::base_kMask_d61aa }, { base_kShift_185f4 }>(
                    x,
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"i == EightBit1::decode(x)");
            rt::check!(
                BitField_u32_13_8::base_is_valid_u32_68029::<{ BitField_u32_13_8::base_kMax_45905 }>(i),
                V8_Fatal,
                c"EightBit2::is_valid(i)"
            );
            x = BitField_u32_13_8::base_encode_u32_83011::<{ BitField_u32_13_8::base_kMax_45905 }, { base_kShift_6949d }>(
                i,
            );
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                i,
                BitField_u32_13_8::base_decode_u32_f0a0f::<
                    { BitField_u32_13_8::base_kMask_4a1db },
                    { base_kShift_6949d },
                >(x),
            );
            rt::check!(_cmp, V8_Fatal, c"i == EightBit2::decode(x)");
        }
        rt::check!(
            !BitField_u32_0_8::base_is_valid_u32_68029::<{ BitField_u32_0_8::base_kMax_27315 }>(256),
            V8_Fatal,
            c"!EightBit1::is_valid(256)"
        );
        rt::check!(
            !BitField_u32_13_8::base_is_valid_u32_68029::<{ BitField_u32_13_8::base_kMax_45905 }>(256),
            V8_Fatal,
            c"!EightBit2::is_valid(256)"
        );
    }
}

pub static ConversionsTest_BitField_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ConversionsTest_BitField_Test_test_info_() {
    *ConversionsTest_BitField_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_2ab5_02ab5);
        string::ctor_0(t_1.p(), c"ConversionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BitField".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    300,
                );
                t_2.live()
            },
            GetTypeId_ConversionsTest(),
            SuiteApiResolver::<ConversionsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                300,
            ),
            SuiteApiResolver::<ConversionsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                300,
            ),
            __Cr_unique_ptr_2ab5_02ab5::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ConversionsTest_BitField_Test>>(TestFactoryImpl::<
                    ConversionsTest_BitField_Test,
                >::internal_new_38f00(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConversionsTest_BitField_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ConversionsTest::dtor(this as *mut ConversionsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionsTest_BitField64_Test {
    pub base: ConversionsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionsTest_BitField64_Test_vtable {
    pub destroy: unsafe fn(*mut ConversionsTest_BitField64_Test),
    pub delete: unsafe fn(*mut ConversionsTest_BitField64_Test),
    pub SetUp: unsafe fn(*mut ConversionsTest_BitField64_Test),
    pub TearDown: unsafe fn(*mut ConversionsTest_BitField64_Test),
    pub TestBody: unsafe fn(*mut ConversionsTest_BitField64_Test),
    pub Setup: unsafe fn(*mut ConversionsTest_BitField64_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConversionsTest_BitField64_Test_VTABLE: rt::Const<(rt::VTable<ConversionsTest_BitField64_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConversionsTest_BitField64_Test_vtable {
            destroy: ConversionsTest_BitField64_Test::dtor,
            delete: |p0| unsafe {
                ConversionsTest_BitField64_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: ConversionsTest_BitField64_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl ConversionsTest_BitField64_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ConversionsTest::ctor(this as *mut ConversionsTest);
        *(this as *mut *const rt::Table) =
            &raw const ConversionsTest_BitField64_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Test most significant bits.
        let mut x: usize = 0xE000_0000_0000_0000;
        rt::check!(
            x == BitField_i32_61_3_usize::base_encode_i32_439fb::<
                { BitField_i32_61_3_usize::base_kMax_c4aec },
                { BitField_i32_61_3_usize::base_kShift_e74dd },
            >(7),
            V8_Fatal,
            c"x == UpperBits::encode(7)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            7,
            BitField_i32_61_3_usize::base_decode_usize_0498b::<
                { BitField_i32_61_3_usize::base_kMask_495e4 },
                { BitField_i32_61_3_usize::base_kShift_e74dd },
            >(x),
        );
        rt::check!(_cmp, V8_Fatal, c"7 == UpperBits::decode(x)");
        // Test the 32/64-bit boundary bits.
        x = 0x0000_0001_8000_0000;
        rt::check!(
            x == BitField_i32_31_2_usize::base_encode_i32_439fb::<
                { BitField_i32_31_2_usize::base_kMax_90b3b },
                { base_kShift_b0fcb },
            >(3),
            V8_Fatal,
            c"x == MiddleBits::encode(3)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            3,
            BitField_i32_31_2_usize::base_decode_usize_0498b::<
                { BitField_i32_31_2_usize::base_kMask_948dd },
                { base_kShift_b0fcb },
            >(x),
        );
        rt::check!(_cmp, V8_Fatal, c"3 == MiddleBits::decode(x)");
    }
}

pub static ConversionsTest_BitField64_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ConversionsTest_BitField64_Test_test_info_() {
    *ConversionsTest_BitField64_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_44e9);
        string::ctor_0(t_1.p(), c"ConversionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BitField64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    336,
                );
                t_2.live()
            },
            GetTypeId_ConversionsTest(),
            SuiteApiResolver::<ConversionsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                336,
            ),
            SuiteApiResolver::<ConversionsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                336,
            ),
            unique_ptr_44e9::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ConversionsTest_BitField64_Test>>(TestFactoryImpl::<
                    ConversionsTest_BitField64_Test,
                >::internal_new_d7234(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConversionsTest_BitField64_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ConversionsTest::dtor(this as *mut ConversionsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionsTest_SpecialIndexParsing_Test {
    pub base: ConversionsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionsTest_SpecialIndexParsing_Test_vtable {
    pub destroy: unsafe fn(*mut ConversionsTest_SpecialIndexParsing_Test),
    pub delete: unsafe fn(*mut ConversionsTest_SpecialIndexParsing_Test),
    pub SetUp: unsafe fn(*mut ConversionsTest_SpecialIndexParsing_Test),
    pub TearDown: unsafe fn(*mut ConversionsTest_SpecialIndexParsing_Test),
    pub TestBody: unsafe fn(*mut ConversionsTest_SpecialIndexParsing_Test),
    pub Setup: unsafe fn(*mut ConversionsTest_SpecialIndexParsing_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConversionsTest_SpecialIndexParsing_Test_VTABLE: rt::Const<(
    rt::VTable<ConversionsTest_SpecialIndexParsing_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConversionsTest_SpecialIndexParsing_Test_vtable {
        destroy: ConversionsTest_SpecialIndexParsing_Test::dtor,
        delete: |p0| unsafe {
            ConversionsTest_SpecialIndexParsing_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ConversionsTest_SpecialIndexParsing_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ConversionsTest_SpecialIndexParsing_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ConversionsTest::ctor(this as *mut ConversionsTest);
        *(this as *mut *const rt::Table) =
            &raw const ConversionsTest_SpecialIndexParsing_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope =
            rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )));
        ConversionsTest::CheckNonArrayIndex(this as *mut ConversionsTest, false, rt::EMPTY.as_ptr());
        ConversionsTest::CheckNonArrayIndex(this as *mut ConversionsTest, false, c"-".as_ptr());
        ConversionsTest::CheckNonArrayIndex(this as *mut ConversionsTest, true, c"0".as_ptr());
        ConversionsTest::CheckNonArrayIndex(this as *mut ConversionsTest, true, c"-0".as_ptr());
        ConversionsTest::CheckNonArrayIndex(this as *mut ConversionsTest, false, c"01".as_ptr());
        ConversionsTest::CheckNonArrayIndex(this as *mut ConversionsTest, false, c"-01".as_ptr());
        ConversionsTest::CheckNonArrayIndex(this as *mut ConversionsTest, true, c"0.5".as_ptr());
        ConversionsTest::CheckNonArrayIndex(this as *mut ConversionsTest, true, c"-0.5".as_ptr());
        ConversionsTest::CheckNonArrayIndex(this as *mut ConversionsTest, true, c"1".as_ptr());
        ConversionsTest::CheckNonArrayIndex(this as *mut ConversionsTest, true, c"-1".as_ptr());
        ConversionsTest::CheckNonArrayIndex(this as *mut ConversionsTest, true, c"10".as_ptr());
        ConversionsTest::CheckNonArrayIndex(this as *mut ConversionsTest, true, c"-10".as_ptr());
        ConversionsTest::CheckNonArrayIndex(this as *mut ConversionsTest, true, c"NaN".as_ptr());
        ConversionsTest::CheckNonArrayIndex(this as *mut ConversionsTest, true, c"Infinity".as_ptr());
        ConversionsTest::CheckNonArrayIndex(this as *mut ConversionsTest, true, c"-Infinity".as_ptr());
        ConversionsTest::CheckNonArrayIndex(this as *mut ConversionsTest, true, c"4294967295".as_ptr());
        ConversionsTest::CheckNonArrayIndex(this as *mut ConversionsTest, true, c"429496.7295".as_ptr());
        ConversionsTest::CheckNonArrayIndex(this as *mut ConversionsTest, true, c"1.3333333333333333".as_ptr());
        ConversionsTest::CheckNonArrayIndex(this as *mut ConversionsTest, false, c"1.3333333333333339".as_ptr());
        ConversionsTest::CheckNonArrayIndex(this as *mut ConversionsTest, true, c"1.333333333333331e+222".as_ptr());
        ConversionsTest::CheckNonArrayIndex(this as *mut ConversionsTest, true, c"-1.3333333333333211e+222".as_ptr());
        ConversionsTest::CheckNonArrayIndex(this as *mut ConversionsTest, false, c"-1.3333333333333311e+222".as_ptr());
        ConversionsTest::CheckNonArrayIndex(this as *mut ConversionsTest, true, c"429496.7295".as_ptr());
        ConversionsTest::CheckNonArrayIndex(this as *mut ConversionsTest, false, c"43s3".as_ptr());
        ConversionsTest::CheckNonArrayIndex(this as *mut ConversionsTest, true, c"4294967296".as_ptr());
        ConversionsTest::CheckNonArrayIndex(this as *mut ConversionsTest, true, c"-4294967296".as_ptr());
        ConversionsTest::CheckNonArrayIndex(this as *mut ConversionsTest, true, c"999999999999999".as_ptr());
        ConversionsTest::CheckNonArrayIndex(this as *mut ConversionsTest, false, c"9999999999999999".as_ptr());
        ConversionsTest::CheckNonArrayIndex(this as *mut ConversionsTest, true, c"-999999999999999".as_ptr());
        ConversionsTest::CheckNonArrayIndex(this as *mut ConversionsTest, false, c"-9999999999999999".as_ptr());
        ConversionsTest::CheckNonArrayIndex(
            this as *mut ConversionsTest,
            false,
            c"42949672964294967296429496729694966".as_ptr(),
        );
    }
}

pub static ConversionsTest_SpecialIndexParsing_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ConversionsTest_SpecialIndexParsing_Test_test_info_() {
    *ConversionsTest_SpecialIndexParsing_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_2392);
            string::ctor_0(t_1.p(), c"ConversionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"SpecialIndexParsing".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        350,
                    );
                    t_2.live()
                },
                GetTypeId_ConversionsTest(),
                SuiteApiResolver::<ConversionsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                    350,
                ),
                SuiteApiResolver::<ConversionsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                    350,
                ),
                unique_ptr_2392::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<ConversionsTest_SpecialIndexParsing_Test>>(
                        TestFactoryImpl::<ConversionsTest_SpecialIndexParsing_Test>::internal_new_b0d54(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl ConversionsTest_SpecialIndexParsing_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ConversionsTest::dtor(this as *mut ConversionsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionsTest_NoHandlesForTryNumberToSize_Test {
    pub base: ConversionsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionsTest_NoHandlesForTryNumberToSize_Test_vtable {
    pub destroy: unsafe fn(*mut ConversionsTest_NoHandlesForTryNumberToSize_Test),
    pub delete: unsafe fn(*mut ConversionsTest_NoHandlesForTryNumberToSize_Test),
    pub SetUp: unsafe fn(*mut ConversionsTest_NoHandlesForTryNumberToSize_Test),
    pub TearDown: unsafe fn(*mut ConversionsTest_NoHandlesForTryNumberToSize_Test),
    pub TestBody: unsafe fn(*mut ConversionsTest_NoHandlesForTryNumberToSize_Test),
    pub Setup:
        unsafe fn(*mut ConversionsTest_NoHandlesForTryNumberToSize_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConversionsTest_NoHandlesForTryNumberToSize_Test_VTABLE: rt::Const<(
    rt::VTable<ConversionsTest_NoHandlesForTryNumberToSize_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConversionsTest_NoHandlesForTryNumberToSize_Test_vtable {
        destroy: ConversionsTest_NoHandlesForTryNumberToSize_Test::dtor,
        delete: |p0| unsafe {
            ConversionsTest_NoHandlesForTryNumberToSize_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ConversionsTest_NoHandlesForTryNumberToSize_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ConversionsTest_NoHandlesForTryNumberToSize_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ConversionsTest::ctor(this as *mut ConversionsTest);
        *(this as *mut *const rt::Table) =
            &raw const ConversionsTest_NoHandlesForTryNumberToSize_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut result: usize = 0;
        let smi = Smi::FromInt(1);
        rt::check!(
            TryNumberToSize(Tagged_Object::new_TaggedImpl_1_usize(smi.base), &raw mut result),
            V8_Fatal,
            c"TryNumberToSize(smi, &result)"
        );
        let _cmp = CmpEQImpl_usize_u32(result, 1);
        rt::check!(_cmp, V8_Fatal, c"result == 1u");
        result = 0;
        {
            let _scope =
                rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                )));
            let heap_number1 =
                DirectHandle::<HeapNumber>::internal_new_T_674_f08ef(FactoryBase::<Factory>::NewHeapNumber::<0>(
                    Isolate::factory(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    )) as *mut FactoryBase<Factory>,
                    2.0,
                ));
            rt::check!(
                TryNumberToSize(
                    Tagged_Object::new_TaggedImpl_1_usize(heap_number1.internal_op_deref_const_6bcd5().base.base),
                    &raw mut result
                ),
                V8_Fatal,
                c"TryNumberToSize(*heap_number1, &result)"
            );
            let _cmp = CmpEQImpl_usize_u32(result, 2);
            rt::check!(_cmp, V8_Fatal, c"result == 2u");
            let heap_number2 =
                DirectHandle::<HeapNumber>::internal_new_T_674_f08ef(FactoryBase::<Factory>::NewHeapNumber::<0>(
                    Isolate::factory(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    )) as *mut FactoryBase<Factory>,
                    usize::MAX as f64 + 10000.0,
                ));
            rt::check!(
                !TryNumberToSize(
                    Tagged_Object::new_TaggedImpl_1_usize(heap_number2.internal_op_deref_const_6bcd5().base.base),
                    &raw mut result
                ),
                V8_Fatal,
                c"!TryNumberToSize(*heap_number2, &result)"
            );
        }
    }
}

pub static ConversionsTest_NoHandlesForTryNumberToSize_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ConversionsTest_NoHandlesForTryNumberToSize_Test_test_info_() {
    *ConversionsTest_NoHandlesForTryNumberToSize_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5bc4);
        string::ctor_0(t_1.p(), c"ConversionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NoHandlesForTryNumberToSize".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    385,
                );
                t_2.live()
            },
            GetTypeId_ConversionsTest(),
            SuiteApiResolver::<ConversionsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                385,
            ),
            SuiteApiResolver::<ConversionsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                385,
            ),
            unique_ptr_5bc4::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ConversionsTest_NoHandlesForTryNumberToSize_Test>>(
                    TestFactoryImpl::<ConversionsTest_NoHandlesForTryNumberToSize_Test>::internal_new_e446a(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConversionsTest_NoHandlesForTryNumberToSize_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ConversionsTest::dtor(this as *mut ConversionsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionsTest_TryNumberToSizeWithMaxSizePlusOne_Test {
    pub base: ConversionsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionsTest_TryNumberToSizeWithMaxSizePlusOne_Test_vtable {
    pub destroy: unsafe fn(*mut ConversionsTest_TryNumberToSizeWithMaxSizePlusOne_Test),
    pub delete: unsafe fn(*mut ConversionsTest_TryNumberToSizeWithMaxSizePlusOne_Test),
    pub SetUp: unsafe fn(*mut ConversionsTest_TryNumberToSizeWithMaxSizePlusOne_Test),
    pub TearDown: unsafe fn(*mut ConversionsTest_TryNumberToSizeWithMaxSizePlusOne_Test),
    pub TestBody: unsafe fn(*mut ConversionsTest_TryNumberToSizeWithMaxSizePlusOne_Test),
    pub Setup: unsafe fn(
        *mut ConversionsTest_TryNumberToSizeWithMaxSizePlusOne_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConversionsTest_TryNumberToSizeWithMaxSizePlusOne_Test_VTABLE: rt::Const<(
    rt::VTable<ConversionsTest_TryNumberToSizeWithMaxSizePlusOne_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConversionsTest_TryNumberToSizeWithMaxSizePlusOne_Test_vtable {
        destroy: ConversionsTest_TryNumberToSizeWithMaxSizePlusOne_Test::dtor,
        delete: |p0| unsafe {
            ConversionsTest_TryNumberToSizeWithMaxSizePlusOne_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ConversionsTest_TryNumberToSizeWithMaxSizePlusOne_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ConversionsTest_TryNumberToSizeWithMaxSizePlusOne_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ConversionsTest::ctor(this as *mut ConversionsTest);
        *(this as *mut *const rt::Table) =
            &raw const ConversionsTest_TryNumberToSizeWithMaxSizePlusOne_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let _scope =
                rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                )));
            // 1 << 64, larger than the limit of size_t.
            let value: f64 = 18446744073709551616.0;
            let mut result: usize = 0;
            let heap_number =
                DirectHandle::<HeapNumber>::internal_new_T_674_f08ef(FactoryBase::<Factory>::NewHeapNumber::<0>(
                    Isolate::factory(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    )) as *mut FactoryBase<Factory>,
                    value,
                ));
            rt::check!(
                !TryNumberToSize(
                    Tagged_Object::new_TaggedImpl_1_usize(heap_number.internal_op_deref_const_6bcd5().base.base),
                    &raw mut result
                ),
                V8_Fatal,
                c"!TryNumberToSize(*heap_number, &result)"
            );
        }
    }
}

pub static ConversionsTest_TryNumberToSizeWithMaxSizePlusOne_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ConversionsTest_TryNumberToSizeWithMaxSizePlusOne_Test_test_info_() {
    *ConversionsTest_TryNumberToSizeWithMaxSizePlusOne_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_be6e);
        string::ctor_0(t_1.p(), c"ConversionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TryNumberToSizeWithMaxSizePlusOne".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    413,
                );
                t_2.live()
            },
            GetTypeId_ConversionsTest(),
            SuiteApiResolver::<ConversionsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                413,
            ),
            SuiteApiResolver::<ConversionsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                413,
            ),
            unique_ptr_be6e::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ConversionsTest_TryNumberToSizeWithMaxSizePlusOne_Test>>(
                    TestFactoryImpl::<ConversionsTest_TryNumberToSizeWithMaxSizePlusOne_Test>::internal_new_70686(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConversionsTest_TryNumberToSizeWithMaxSizePlusOne_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ConversionsTest::dtor(this as *mut ConversionsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionsTest_PositiveNumberToUint32_Test {
    pub base: ConversionsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionsTest_PositiveNumberToUint32_Test_vtable {
    pub destroy: unsafe fn(*mut ConversionsTest_PositiveNumberToUint32_Test),
    pub delete: unsafe fn(*mut ConversionsTest_PositiveNumberToUint32_Test),
    pub SetUp: unsafe fn(*mut ConversionsTest_PositiveNumberToUint32_Test),
    pub TearDown: unsafe fn(*mut ConversionsTest_PositiveNumberToUint32_Test),
    pub TestBody: unsafe fn(*mut ConversionsTest_PositiveNumberToUint32_Test),
    pub Setup: unsafe fn(*mut ConversionsTest_PositiveNumberToUint32_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConversionsTest_PositiveNumberToUint32_Test_VTABLE: rt::Const<(
    rt::VTable<ConversionsTest_PositiveNumberToUint32_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConversionsTest_PositiveNumberToUint32_Test_vtable {
        destroy: ConversionsTest_PositiveNumberToUint32_Test::dtor,
        delete: |p0| unsafe {
            ConversionsTest_PositiveNumberToUint32_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ConversionsTest_PositiveNumberToUint32_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ConversionsTest_PositiveNumberToUint32_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ConversionsTest::ctor(this as *mut ConversionsTest);
        *(this as *mut *const rt::Table) =
            &raw const ConversionsTest_PositiveNumberToUint32_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let factory = Isolate::factory(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
        let max: u32 = u32::MAX;
        let _scope =
            rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )));
        // Test Smi conversions.
        let mut number = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
            Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(0).base),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(PositiveNumberToUint32(number.internal_op_deref_const_1a7e3()), 0);
        rt::check!(_cmp, V8_Fatal, c"PositiveNumberToUint32(*number) == 0u");
        number = DirectHandle::<Object>::new_T_669::<Smi>(direct_handle_Smi(
            Smi::FromInt(-1),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        ));
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(PositiveNumberToUint32(number.internal_op_deref_const_1a7e3()), 0);
        rt::check!(_cmp, V8_Fatal, c"PositiveNumberToUint32(*number) == 0u");
        number = DirectHandle::<Object>::new_T_669::<Smi>(direct_handle_Smi(
            Smi::FromInt(-1),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        ));
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(PositiveNumberToUint32(number.internal_op_deref_const_1a7e3()), 0);
        rt::check!(_cmp, V8_Fatal, c"PositiveNumberToUint32(*number) == 0u");
        number = DirectHandle::<Object>::new_T_669::<Smi>(direct_handle_Smi(
            Smi::FromInt(Smi::kMinValue),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        ));
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(PositiveNumberToUint32(number.internal_op_deref_const_1a7e3()), 0);
        rt::check!(_cmp, V8_Fatal, c"PositiveNumberToUint32(*number) == 0u");
        number = DirectHandle::<Object>::new_T_669::<Smi>(direct_handle_Smi(
            Smi::FromInt(Smi::kMaxValue),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        ));
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            PositiveNumberToUint32(number.internal_op_deref_const_1a7e3()),
            Smi::kMaxValue as u32,
        );
        rt::check!(_cmp, V8_Fatal, c"PositiveNumberToUint32(*number) == static_cast<uint32_t>(Smi::kMaxValue)");
        // Test Double conversions.
        number = DirectHandle::<Object>::internal_new_T_674_84c5b::<HeapNumber>(
            FactoryBase::<Factory>::NewHeapNumber::<0>(factory as *mut FactoryBase<Factory>, 0.0),
        );
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(PositiveNumberToUint32(number.internal_op_deref_const_1a7e3()), 0);
        rt::check!(_cmp, V8_Fatal, c"PositiveNumberToUint32(*number) == 0u");
        number = DirectHandle::<Object>::internal_new_T_674_84c5b::<HeapNumber>(
            FactoryBase::<Factory>::NewHeapNumber::<0>(factory as *mut FactoryBase<Factory>, 0.999),
        );
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(PositiveNumberToUint32(number.internal_op_deref_const_1a7e3()), 0);
        rt::check!(_cmp, V8_Fatal, c"PositiveNumberToUint32(*number) == 0u");
        number = DirectHandle::<Object>::internal_new_T_674_84c5b::<HeapNumber>(
            FactoryBase::<Factory>::NewHeapNumber::<0>(factory as *mut FactoryBase<Factory>, 1.999),
        );
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(PositiveNumberToUint32(number.internal_op_deref_const_1a7e3()), 1);
        rt::check!(_cmp, V8_Fatal, c"PositiveNumberToUint32(*number) == 1u");
        number = DirectHandle::<Object>::internal_new_T_674_84c5b::<HeapNumber>(
            FactoryBase::<Factory>::NewHeapNumber::<0>(factory as *mut FactoryBase<Factory>, -12.0),
        );
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(PositiveNumberToUint32(number.internal_op_deref_const_1a7e3()), 0);
        rt::check!(_cmp, V8_Fatal, c"PositiveNumberToUint32(*number) == 0u");
        number = DirectHandle::<Object>::internal_new_T_674_84c5b::<HeapNumber>(
            FactoryBase::<Factory>::NewHeapNumber::<0>(factory as *mut FactoryBase<Factory>, 12000.0),
        );
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(PositiveNumberToUint32(number.internal_op_deref_const_1a7e3()), 12000);
        rt::check!(_cmp, V8_Fatal, c"PositiveNumberToUint32(*number) == 12000u");
        number =
            DirectHandle::<Object>::internal_new_T_674_84c5b::<HeapNumber>(FactoryBase::<Factory>::NewHeapNumber::<0>(
                factory as *mut FactoryBase<Factory>,
                Smi::kMaxValue as f64 + 1.0,
            ));
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            PositiveNumberToUint32(number.internal_op_deref_const_1a7e3()),
            Smi::kMaxValue as u32 + 1,
        );
        rt::check!(_cmp, V8_Fatal, c"PositiveNumberToUint32(*number) == static_cast<uint32_t>(Smi::kMaxValue) + 1");
        number = DirectHandle::<Object>::internal_new_T_674_84c5b::<HeapNumber>(
            FactoryBase::<Factory>::NewHeapNumber::<0>(factory as *mut FactoryBase<Factory>, max as f64),
        );
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(PositiveNumberToUint32(number.internal_op_deref_const_1a7e3()), max);
        rt::check!(_cmp, V8_Fatal, c"PositiveNumberToUint32(*number) == max");
        number = DirectHandle::<Object>::internal_new_T_674_84c5b::<HeapNumber>(
            FactoryBase::<Factory>::NewHeapNumber::<0>(factory as *mut FactoryBase<Factory>, max as f64 * 1e03),
        );
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(PositiveNumberToUint32(number.internal_op_deref_const_1a7e3()), max);
        rt::check!(_cmp, V8_Fatal, c"PositiveNumberToUint32(*number) == max");
        number = DirectHandle::<Object>::internal_new_T_674_84c5b::<HeapNumber>(
            FactoryBase::<Factory>::NewHeapNumber::<0>(factory as *mut FactoryBase<Factory>, f64::MAX),
        );
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(PositiveNumberToUint32(number.internal_op_deref_const_1a7e3()), max);
        rt::check!(_cmp, V8_Fatal, c"PositiveNumberToUint32(*number) == max");
        number = DirectHandle::<Object>::internal_new_T_674_84c5b::<HeapNumber>(
            FactoryBase::<Factory>::NewHeapNumber::<0>(factory as *mut FactoryBase<Factory>, f64::INFINITY),
        );
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(PositiveNumberToUint32(number.internal_op_deref_const_1a7e3()), max);
        rt::check!(_cmp, V8_Fatal, c"PositiveNumberToUint32(*number) == max");
        number = DirectHandle::<Object>::internal_new_T_674_84c5b::<HeapNumber>(
            FactoryBase::<Factory>::NewHeapNumber::<0>(factory as *mut FactoryBase<Factory>, -1.0 * f64::INFINITY),
        );
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(PositiveNumberToUint32(number.internal_op_deref_const_1a7e3()), 0);
        rt::check!(_cmp, V8_Fatal, c"PositiveNumberToUint32(*number) == 0u");
        number = DirectHandle::<Object>::internal_new_T_674_84c5b::<HeapNumber>(
            FactoryBase::<Factory>::NewHeapNumber::<0>(factory as *mut FactoryBase<Factory>, nan(rt::EMPTY.as_ptr())),
        );
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(PositiveNumberToUint32(number.internal_op_deref_const_1a7e3()), 0);
        rt::check!(_cmp, V8_Fatal, c"PositiveNumberToUint32(*number) == 0u");
    }
}

pub static ConversionsTest_PositiveNumberToUint32_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ConversionsTest_PositiveNumberToUint32_Test_test_info_() {
    *ConversionsTest_PositiveNumberToUint32_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3f8f);
        string::ctor_0(t_1.p(), c"ConversionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PositiveNumberToUint32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    425,
                );
                t_2.live()
            },
            GetTypeId_ConversionsTest(),
            SuiteApiResolver::<ConversionsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                425,
            ),
            SuiteApiResolver::<ConversionsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                425,
            ),
            unique_ptr_3f8f::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ConversionsTest_PositiveNumberToUint32_Test>>(
                    TestFactoryImpl::<ConversionsTest_PositiveNumberToUint32_Test>::internal_new_aafa6(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConversionsTest_PositiveNumberToUint32_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ConversionsTest::dtor(this as *mut ConversionsTest); }
}

// Some random offsets, mostly at 'suspicious' bit boundaries.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntStringPair {
    pub integer: i32,
    pub string: string,
}

impl rt::Destroy for IntStringPair {
    #[inline(always)]
    unsafe fn destroy(this: *mut IntStringPair) { IntStringPair::dtor(this) }
}

impl IntStringPair {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { string::__Cr_dtor_8796b(&raw mut (*this).string); }
}

pub static int_pairs: rt::Global<[IntStringPair; 9]> = rt::Global::zeroed();

pub unsafe fn start_int_pairs() {
    let a_1 = int_pairs.p() as *mut IntStringPair;
    (*a_1).integer = 0;
    string::ctor_0(&raw mut (*a_1).string, c"0".as_ptr(), rt::zeroed!(allocator<i8>));
    let v_2 = a_1.add(1);
    (*v_2).integer = 101;
    string::ctor_0(&raw mut (*v_2).string, c"101".as_ptr(), rt::zeroed!(allocator<i8>));
    let v_3 = a_1.add(2);
    (*v_3).integer = -1;
    string::ctor_0(&raw mut (*v_3).string, c"-1".as_ptr(), rt::zeroed!(allocator<i8>));
    let v_4 = a_1.add(3);
    (*v_4).integer = 1024;
    string::ctor_0(&raw mut (*v_4).string, c"1024".as_ptr(), rt::zeroed!(allocator<i8>));
    let v_5 = a_1.add(4);
    (*v_5).integer = 200000;
    string::ctor_0(&raw mut (*v_5).string, c"200000".as_ptr(), rt::zeroed!(allocator<i8>));
    let v_6 = a_1.add(5);
    (*v_6).integer = -1024;
    string::ctor_0(&raw mut (*v_6).string, c"-1024".as_ptr(), rt::zeroed!(allocator<i8>));
    let v_7 = a_1.add(6);
    (*v_7).integer = -200000;
    string::ctor_0(&raw mut (*v_7).string, c"-200000".as_ptr(), rt::zeroed!(allocator<i8>));
    let v_8 = a_1.add(7);
    (*v_8).integer = kMinInt;
    string::ctor_0(&raw mut (*v_8).string, c"-2147483648".as_ptr(), rt::zeroed!(allocator<i8>));
    let v_9 = a_1.add(8);
    (*v_9).integer = kMaxInt;
    string::ctor_0(&raw mut (*v_9).string, c"2147483647".as_ptr(), rt::zeroed!(allocator<i8>));
    rt::at_exit!(int_pairs.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionsTest_IntToStringView_Test {
    pub base: ConversionsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionsTest_IntToStringView_Test_vtable {
    pub destroy: unsafe fn(*mut ConversionsTest_IntToStringView_Test),
    pub delete: unsafe fn(*mut ConversionsTest_IntToStringView_Test),
    pub SetUp: unsafe fn(*mut ConversionsTest_IntToStringView_Test),
    pub TearDown: unsafe fn(*mut ConversionsTest_IntToStringView_Test),
    pub TestBody: unsafe fn(*mut ConversionsTest_IntToStringView_Test),
    pub Setup: unsafe fn(*mut ConversionsTest_IntToStringView_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConversionsTest_IntToStringView_Test_VTABLE: rt::Const<(
    rt::VTable<ConversionsTest_IntToStringView_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConversionsTest_IntToStringView_Test_vtable {
        destroy: ConversionsTest_IntToStringView_Test::dtor,
        delete: |p0| unsafe {
            ConversionsTest_IntToStringView_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ConversionsTest_IntToStringView_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ConversionsTest_IntToStringView_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ConversionsTest::ctor(this as *mut ConversionsTest);
        *(this as *mut *const rt::Table) =
            &raw const ConversionsTest_IntToStringView_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut buf = unique_ptr_i8_array::new_445(rt::operator_new(size_of::<[i8; 4096]>()) as *mut i8);
        let _buf = rt::guard(&raw mut buf);
        let mut i: usize = 0;
        while i < rt::len(int_pairs.p()) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t_2, string);
                    EqHelper::Compare_string_string(
                        &raw mut gtest_ar,
                        c"std::string(IntToStringView(int_pairs[i].integer, {buf.get(), 4096}))".as_ptr(),
                        c"int_pairs[i].string".as_ptr(),
                        {
                            string::ctor_string_view_0(
                                t_2.p(),
                                IntToStringView(
                                    (*(int_pairs.p() as *mut IntStringPair).add(i)).integer,
                                    base_Vector_02473::<i8>::new_T_usize(buf.get(), 4096),
                                ),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_2.live()
                        },
                        &raw const (*(int_pairs.p() as *mut IntStringPair).add(i)).string,
                    );
                }
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_3, Message);
                        rt::temp!(t_5, AssertHelper);
                        Message::ctor(t_3.p());
                        let a_4 = t_3.live() as *const Message;
                        AssertHelper::ctor(
                            t_5.p(),
                            TestPartResult::kFatalFailure,
                            c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                            493,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_5.live(), a_4);
                    }
                    return;
                }
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static ConversionsTest_IntToStringView_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ConversionsTest_IntToStringView_Test_test_info_() {
    *ConversionsTest_IntToStringView_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c41b);
        string::ctor_0(t_1.p(), c"ConversionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IntToStringView".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    487,
                );
                t_2.live()
            },
            GetTypeId_ConversionsTest(),
            SuiteApiResolver::<ConversionsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                487,
            ),
            SuiteApiResolver::<ConversionsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                487,
            ),
            unique_ptr_c41b::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<ConversionsTest_IntToStringView_Test>>(TestFactoryImpl::<
                        ConversionsTest_IntToStringView_Test,
                    >::internal_new_939d3(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConversionsTest_IntToStringView_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ConversionsTest::dtor(this as *mut ConversionsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoubleStringPair {
    pub number: f64,
    pub string: string,
}

impl rt::Destroy for DoubleStringPair {
    #[inline(always)]
    unsafe fn destroy(this: *mut DoubleStringPair) { DoubleStringPair::dtor(this) }
}

impl DoubleStringPair {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { string::__Cr_dtor_8796b(&raw mut (*this).string); }
}

pub static double_pairs: rt::Global<[DoubleStringPair; 6]> = rt::Global::zeroed();

pub unsafe fn start_double_pairs() {
    let a_1 = double_pairs.p() as *mut DoubleStringPair;
    (*a_1).number = 0.0;
    string::ctor_0(&raw mut (*a_1).string, c"0".as_ptr(), rt::zeroed!(allocator<i8>));
    let v_2 = a_1.add(1);
    (*v_2).number = kMinInt as f64;
    string::ctor_0(&raw mut (*v_2).string, c"-2147483648".as_ptr(), rt::zeroed!(allocator<i8>));
    let v_3 = a_1.add(2);
    (*v_3).number = kMaxInt as f64;
    string::ctor_0(&raw mut (*v_3).string, c"2147483647".as_ptr(), rt::zeroed!(allocator<i8>));
    let v_4 = a_1.add(3);
    (*v_4).number = -0.0;
    string::ctor_0(&raw mut (*v_4).string, c"0".as_ptr(), rt::zeroed!(allocator<i8>));
    let v_5 = a_1.add(4);
    (*v_5).number = 1.1;
    string::ctor_0(&raw mut (*v_5).string, c"1.1".as_ptr(), rt::zeroed!(allocator<i8>));
    let v_6 = a_1.add(5);
    (*v_6).number = 0.1;
    string::ctor_0(&raw mut (*v_6).string, c"0.1".as_ptr(), rt::zeroed!(allocator<i8>));
    rt::at_exit!(double_pairs.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionsTest_DoubleToStringView_Test {
    pub base: ConversionsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionsTest_DoubleToStringView_Test_vtable {
    pub destroy: unsafe fn(*mut ConversionsTest_DoubleToStringView_Test),
    pub delete: unsafe fn(*mut ConversionsTest_DoubleToStringView_Test),
    pub SetUp: unsafe fn(*mut ConversionsTest_DoubleToStringView_Test),
    pub TearDown: unsafe fn(*mut ConversionsTest_DoubleToStringView_Test),
    pub TestBody: unsafe fn(*mut ConversionsTest_DoubleToStringView_Test),
    pub Setup: unsafe fn(*mut ConversionsTest_DoubleToStringView_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConversionsTest_DoubleToStringView_Test_VTABLE: rt::Const<(
    rt::VTable<ConversionsTest_DoubleToStringView_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConversionsTest_DoubleToStringView_Test_vtable {
        destroy: ConversionsTest_DoubleToStringView_Test::dtor,
        delete: |p0| unsafe {
            ConversionsTest_DoubleToStringView_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ConversionsTest_DoubleToStringView_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ConversionsTest_DoubleToStringView_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ConversionsTest::ctor(this as *mut ConversionsTest);
        *(this as *mut *const rt::Table) =
            &raw const ConversionsTest_DoubleToStringView_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut buf = unique_ptr_i8_array::new_445(rt::operator_new(size_of::<[i8; 4096]>()) as *mut i8);
        let _buf = rt::guard(&raw mut buf);
        let mut i: usize = 0;
        while i < rt::len(double_pairs.p()) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t_2, string);
                    EqHelper::Compare_string_string(
                        &raw mut gtest_ar,
                        c"std::string(DoubleToStringView(double_pairs[i].number, {buf.get(), 4096}))".as_ptr(),
                        c"double_pairs[i].string".as_ptr(),
                        {
                            string::ctor_string_view_0(
                                t_2.p(),
                                DoubleToStringView(
                                    (*(double_pairs.p() as *mut DoubleStringPair).add(i)).number,
                                    base_Vector_02473::<i8>::new_T_usize(buf.get(), 4096),
                                ),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_2.live()
                        },
                        &raw const (*(double_pairs.p() as *mut DoubleStringPair).add(i)).string,
                    );
                }
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_3, Message);
                        rt::temp!(t_5, AssertHelper);
                        Message::ctor(t_3.p());
                        let a_4 = t_3.live() as *const Message;
                        AssertHelper::ctor(
                            t_5.p(),
                            TestPartResult::kFatalFailure,
                            c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                            518,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_5.live(), a_4);
                    }
                    return;
                }
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static ConversionsTest_DoubleToStringView_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ConversionsTest_DoubleToStringView_Test_test_info_() {
    *ConversionsTest_DoubleToStringView_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_c921);
            string::ctor_0(t_1.p(), c"ConversionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"DoubleToStringView".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        512,
                    );
                    t_2.live()
                },
                GetTypeId_ConversionsTest(),
                SuiteApiResolver::<ConversionsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                    512,
                ),
                SuiteApiResolver::<ConversionsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                    512,
                ),
                unique_ptr_c921::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<ConversionsTest_DoubleToStringView_Test>>(
                        TestFactoryImpl::<ConversionsTest_DoubleToStringView_Test>::internal_new_7311c(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl ConversionsTest_DoubleToStringView_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ConversionsTest::dtor(this as *mut ConversionsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoubleInt32Pair {
    pub number: f64,
    pub integer: i32,
}

pub static double_int32_pairs: rt::Global<[DoubleInt32Pair; 14]> = rt::Global::new([
    DoubleInt32Pair { number: 0.0, integer: 0 },
    DoubleInt32Pair { number: -0.0, integer: 0 },
    DoubleInt32Pair { number: f64::NAN, integer: 0 },
    DoubleInt32Pair { number: f64::INFINITY, integer: 0 },
    DoubleInt32Pair { number: f64::NEG_INFINITY, integer: 0 },
    DoubleInt32Pair { number: 3.14, integer: 3 },
    DoubleInt32Pair { number: 1.99, integer: 1 },
    DoubleInt32Pair { number: -1.99, integer: -1 },
    DoubleInt32Pair { number: -2147483648.0, integer: kMinInt },
    DoubleInt32Pair { number: 2147483647.0, integer: kMaxInt },
    DoubleInt32Pair { number: kMaxSafeInteger, integer: -1 },
    DoubleInt32Pair { number: kMinSafeInteger, integer: 1 },
    DoubleInt32Pair { number: 9007199254740992.0, integer: 0 },
    DoubleInt32Pair { number: -9007199254740992.0, integer: 0 },
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionsTest_DoubleToInt32_Test {
    pub base: ConversionsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionsTest_DoubleToInt32_Test_vtable {
    pub destroy: unsafe fn(*mut ConversionsTest_DoubleToInt32_Test),
    pub delete: unsafe fn(*mut ConversionsTest_DoubleToInt32_Test),
    pub SetUp: unsafe fn(*mut ConversionsTest_DoubleToInt32_Test),
    pub TearDown: unsafe fn(*mut ConversionsTest_DoubleToInt32_Test),
    pub TestBody: unsafe fn(*mut ConversionsTest_DoubleToInt32_Test),
    pub Setup: unsafe fn(*mut ConversionsTest_DoubleToInt32_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConversionsTest_DoubleToInt32_Test_VTABLE: rt::Const<(
    rt::VTable<ConversionsTest_DoubleToInt32_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConversionsTest_DoubleToInt32_Test_vtable {
        destroy: ConversionsTest_DoubleToInt32_Test::dtor,
        delete: |p0| unsafe {
            ConversionsTest_DoubleToInt32_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ConversionsTest_DoubleToInt32_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ConversionsTest_DoubleToInt32_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ConversionsTest::ctor(this as *mut ConversionsTest);
        *(this as *mut *const rt::Table) =
            &raw const ConversionsTest_DoubleToInt32_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut i: usize = 0;
        while i < rt::len(double_int32_pairs.p()) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i32_i32(
                    &raw mut gtest_ar,
                    c"DoubleToInt32(double_int32_pairs[i].number)".as_ptr(),
                    c"double_int32_pairs[i].integer".as_ptr(),
                    &DoubleToInt32((*(double_int32_pairs.p() as *mut DoubleInt32Pair).add(i)).number),
                    &raw const (*(double_int32_pairs.p() as *mut DoubleInt32Pair).add(i)).integer,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor(
                            t_3.p(),
                            TestPartResult::kFatalFailure,
                            c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                            547,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                    return;
                }
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static ConversionsTest_DoubleToInt32_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ConversionsTest_DoubleToInt32_Test_test_info_() {
    *ConversionsTest_DoubleToInt32_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4a11);
        string::ctor_0(t_1.p(), c"ConversionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DoubleToInt32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    544,
                );
                t_2.live()
            },
            GetTypeId_ConversionsTest(),
            SuiteApiResolver::<ConversionsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                544,
            ),
            SuiteApiResolver::<ConversionsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                544,
            ),
            unique_ptr_4a11::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ConversionsTest_DoubleToInt32_Test>>(TestFactoryImpl::<
                    ConversionsTest_DoubleToInt32_Test,
                >::internal_new_27e63(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConversionsTest_DoubleToInt32_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ConversionsTest::dtor(this as *mut ConversionsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoubleInt64Pair {
    pub number: f64,
    pub integer: isize,
}

pub static double_int64_pairs: rt::Global<[DoubleInt64Pair; 15]> = rt::Global::new([
    DoubleInt64Pair { number: 0.0, integer: 0 },
    DoubleInt64Pair { number: -0.0, integer: 0 },
    DoubleInt64Pair { number: f64::NAN, integer: 0 },
    DoubleInt64Pair { number: f64::INFINITY, integer: 0 },
    DoubleInt64Pair { number: f64::NEG_INFINITY, integer: 0 },
    DoubleInt64Pair { number: 3.14, integer: 3 },
    DoubleInt64Pair { number: 1.99, integer: 1 },
    DoubleInt64Pair { number: -1.99, integer: -1 },
    DoubleInt64Pair { number: kMinSafeInteger, integer: -9007199254740991 },
    DoubleInt64Pair { number: kMaxSafeInteger, integer: kMaxSafeIntegerUint64 as isize },
    DoubleInt64Pair { number: -9007199254740992.0, integer: -9007199254740992 },
    DoubleInt64Pair { number: 9007199254740992.0, integer: kMaxSafeIntegerUint64 as isize + 1 },
    DoubleInt64Pair { number: -9.223372036854776e18, integer: isize::MIN },
    DoubleInt64Pair { number: 9.223372036854776e18, integer: isize::MIN },
    DoubleInt64Pair { number: 9.223372036854775e18, integer: ((1u64 << 63) - 1024) as isize },
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionsTest_DoubleToWebIDLInt64_Test {
    pub base: ConversionsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionsTest_DoubleToWebIDLInt64_Test_vtable {
    pub destroy: unsafe fn(*mut ConversionsTest_DoubleToWebIDLInt64_Test),
    pub delete: unsafe fn(*mut ConversionsTest_DoubleToWebIDLInt64_Test),
    pub SetUp: unsafe fn(*mut ConversionsTest_DoubleToWebIDLInt64_Test),
    pub TearDown: unsafe fn(*mut ConversionsTest_DoubleToWebIDLInt64_Test),
    pub TestBody: unsafe fn(*mut ConversionsTest_DoubleToWebIDLInt64_Test),
    pub Setup: unsafe fn(*mut ConversionsTest_DoubleToWebIDLInt64_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConversionsTest_DoubleToWebIDLInt64_Test_VTABLE: rt::Const<(
    rt::VTable<ConversionsTest_DoubleToWebIDLInt64_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConversionsTest_DoubleToWebIDLInt64_Test_vtable {
        destroy: ConversionsTest_DoubleToWebIDLInt64_Test::dtor,
        delete: |p0| unsafe {
            ConversionsTest_DoubleToWebIDLInt64_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ConversionsTest_DoubleToWebIDLInt64_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ConversionsTest_DoubleToWebIDLInt64_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ConversionsTest::ctor(this as *mut ConversionsTest);
        *(this as *mut *const rt::Table) =
            &raw const ConversionsTest_DoubleToWebIDLInt64_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut i: usize = 0;
        while i < rt::len(double_int64_pairs.p()) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare(
                    &raw mut gtest_ar,
                    c"DoubleToWebIDLInt64(double_int64_pairs[i].number)".as_ptr(),
                    c"double_int64_pairs[i].integer".as_ptr(),
                    DoubleToWebIDLInt64((*(double_int64_pairs.p() as *mut DoubleInt64Pair).add(i)).number),
                    (*(double_int64_pairs.p() as *mut DoubleInt64Pair).add(i)).integer,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor(
                            t_3.p(),
                            TestPartResult::kFatalFailure,
                            c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                            580,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                    return;
                }
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static ConversionsTest_DoubleToWebIDLInt64_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ConversionsTest_DoubleToWebIDLInt64_Test_test_info_() {
    *ConversionsTest_DoubleToWebIDLInt64_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, __Cr_unique_ptr_5b9b_45b9b);
            string::ctor_0(t_1.p(), c"ConversionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"DoubleToWebIDLInt64".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        577,
                    );
                    t_2.live()
                },
                GetTypeId_ConversionsTest(),
                SuiteApiResolver::<ConversionsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                    577,
                ),
                SuiteApiResolver::<ConversionsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/numbers/conversions-unittest.cc".as_ptr(),
                    577,
                ),
                __Cr_unique_ptr_5b9b_45b9b::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<ConversionsTest_DoubleToWebIDLInt64_Test>>(
                        TestFactoryImpl::<ConversionsTest_DoubleToWebIDLInt64_Test>::internal_new_451cf(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl ConversionsTest_DoubleToWebIDLInt64_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ConversionsTest::dtor(this as *mut ConversionsTest); }
}
