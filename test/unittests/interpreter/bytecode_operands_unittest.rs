// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/interpreter/bytecode-operands-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{make_unique_T_712, unique_ptr_56a1, unique_ptr_e138};
use crate::lib::string::basic_string;
use crate::src::base::logging::V8_Fatal;
use crate::src::interpreter::bytecode_operands::{BytecodeOperands, operand_type};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetTestTypeId, MakeAndRegisterTestInfo};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsTest_IsScalableSignedByte_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsTest_IsScalableSignedByte_Test_vtable {
    pub destroy: unsafe fn(*mut BytecodeOperandsTest_IsScalableSignedByte_Test),
    pub delete: unsafe fn(*mut BytecodeOperandsTest_IsScalableSignedByte_Test),
    pub SetUp: unsafe fn(*mut BytecodeOperandsTest_IsScalableSignedByte_Test),
    pub TearDown: unsafe fn(*mut BytecodeOperandsTest_IsScalableSignedByte_Test),
    pub TestBody: unsafe fn(*mut BytecodeOperandsTest_IsScalableSignedByte_Test),
    pub Setup:
        unsafe fn(*mut BytecodeOperandsTest_IsScalableSignedByte_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytecodeOperandsTest_IsScalableSignedByte_Test_VTABLE: rt::Const<(
    rt::VTable<BytecodeOperandsTest_IsScalableSignedByte_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeOperandsTest_IsScalableSignedByte_Test_vtable {
        destroy: BytecodeOperandsTest_IsScalableSignedByte_Test::dtor,
        delete: |p0| unsafe {
            BytecodeOperandsTest_IsScalableSignedByte_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BytecodeOperandsTest_IsScalableSignedByte_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BytecodeOperandsTest_IsScalableSignedByte_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const BytecodeOperandsTest_IsScalableSignedByte_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::check!(
            BytecodeOperands::IsScalableSignedByte(operand_type::kReg),
            V8_Fatal,
            c"BytecodeOperands::IsScalableSignedByte(OperandType::kReg)"
        );
        rt::check!(
            BytecodeOperands::IsScalableSignedByte(operand_type::kRegList),
            V8_Fatal,
            c"BytecodeOperands::IsScalableSignedByte(OperandType::kRegList)"
        );
        rt::check!(
            BytecodeOperands::IsScalableSignedByte(operand_type::kRegPair),
            V8_Fatal,
            c"BytecodeOperands::IsScalableSignedByte(OperandType::kRegPair)"
        );
        rt::check!(
            BytecodeOperands::IsScalableSignedByte(operand_type::kRegOut),
            V8_Fatal,
            c"BytecodeOperands::IsScalableSignedByte(OperandType::kRegOut)"
        );
        rt::check!(
            BytecodeOperands::IsScalableSignedByte(operand_type::kRegOutList),
            V8_Fatal,
            c"BytecodeOperands::IsScalableSignedByte(OperandType::kRegOutList)"
        );
        rt::check!(
            BytecodeOperands::IsScalableSignedByte(operand_type::kRegOutPair),
            V8_Fatal,
            c"BytecodeOperands::IsScalableSignedByte(OperandType::kRegOutPair)"
        );
        rt::check!(
            BytecodeOperands::IsScalableSignedByte(operand_type::kRegOutTriple),
            V8_Fatal,
            c"BytecodeOperands::IsScalableSignedByte(OperandType::kRegOutTriple)"
        );
        rt::check!(
            BytecodeOperands::IsScalableSignedByte(operand_type::kRegInOut),
            V8_Fatal,
            c"BytecodeOperands::IsScalableSignedByte(OperandType::kRegInOut)"
        );
        rt::check!(
            BytecodeOperands::IsScalableSignedByte(operand_type::kImm),
            V8_Fatal,
            c"BytecodeOperands::IsScalableSignedByte(OperandType::kImm)"
        );
        rt::check!(
            !BytecodeOperands::IsScalableSignedByte(operand_type::kNone),
            V8_Fatal,
            c"!BytecodeOperands::IsScalableSignedByte(OperandType::kNone)"
        );
        rt::check!(
            !BytecodeOperands::IsScalableSignedByte(operand_type::kFlag8),
            V8_Fatal,
            c"!BytecodeOperands::IsScalableSignedByte(OperandType::kFlag8)"
        );
        rt::check!(
            !BytecodeOperands::IsScalableSignedByte(operand_type::kFlag16),
            V8_Fatal,
            c"!BytecodeOperands::IsScalableSignedByte(OperandType::kFlag16)"
        );
        rt::check!(
            !BytecodeOperands::IsScalableSignedByte(operand_type::kIntrinsicId),
            V8_Fatal,
            c"!BytecodeOperands::IsScalableSignedByte(OperandType::kIntrinsicId)"
        );
        rt::check!(
            !BytecodeOperands::IsScalableSignedByte(operand_type::kRuntimeId),
            V8_Fatal,
            c"!BytecodeOperands::IsScalableSignedByte(OperandType::kRuntimeId)"
        );
        rt::check!(
            !BytecodeOperands::IsScalableSignedByte(operand_type::kNativeContextIndex),
            V8_Fatal,
            c"!BytecodeOperands::IsScalableSignedByte(OperandType::kNativeContextIndex)"
        );
        rt::check!(
            !BytecodeOperands::IsScalableSignedByte(operand_type::kAbortReason),
            V8_Fatal,
            c"!BytecodeOperands::IsScalableSignedByte(OperandType::kAbortReason)"
        );
        rt::check!(
            !BytecodeOperands::IsScalableSignedByte(operand_type::kEmbeddedFeedback),
            V8_Fatal,
            c"!BytecodeOperands::IsScalableSignedByte(OperandType::kEmbeddedFeedback)"
        );
        rt::check!(
            !BytecodeOperands::IsScalableSignedByte(operand_type::kConstantPoolIndex),
            V8_Fatal,
            c"!BytecodeOperands::IsScalableSignedByte(OperandType::kConstantPoolIndex)"
        );
        rt::check!(
            !BytecodeOperands::IsScalableSignedByte(operand_type::kFeedbackSlot),
            V8_Fatal,
            c"!BytecodeOperands::IsScalableSignedByte(OperandType::kFeedbackSlot)"
        );
        rt::check!(
            !BytecodeOperands::IsScalableSignedByte(operand_type::kContextSlot),
            V8_Fatal,
            c"!BytecodeOperands::IsScalableSignedByte(OperandType::kContextSlot)"
        );
        rt::check!(
            !BytecodeOperands::IsScalableSignedByte(operand_type::kCoverageSlot),
            V8_Fatal,
            c"!BytecodeOperands::IsScalableSignedByte(OperandType::kCoverageSlot)"
        );
        rt::check!(
            !BytecodeOperands::IsScalableSignedByte(operand_type::kUImm),
            V8_Fatal,
            c"!BytecodeOperands::IsScalableSignedByte(OperandType::kUImm)"
        );
        rt::check!(
            !BytecodeOperands::IsScalableSignedByte(operand_type::kRegCount),
            V8_Fatal,
            c"!BytecodeOperands::IsScalableSignedByte(OperandType::kRegCount)"
        );
    }
}

pub static BytecodeOperandsTest_IsScalableSignedByte_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BytecodeOperandsTest_IsScalableSignedByte_Test_test_info_() {
    *BytecodeOperandsTest_IsScalableSignedByte_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e138);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BytecodeOperandsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IsScalableSignedByte".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/interpreter/bytecode-operands-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    17,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/interpreter/bytecode-operands-unittest.cc".as_ptr(),
                17,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/interpreter/bytecode-operands-unittest.cc".as_ptr(),
                17,
            ),
            unique_ptr_e138::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BytecodeOperandsTest_IsScalableSignedByte_Test>>(
                    TestFactoryImpl::<BytecodeOperandsTest_IsScalableSignedByte_Test>::internal_new_2c05a(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeOperandsTest_IsScalableSignedByte_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsTest_IsScalableUnsignedByte_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsTest_IsScalableUnsignedByte_Test_vtable {
    pub destroy: unsafe fn(*mut BytecodeOperandsTest_IsScalableUnsignedByte_Test),
    pub delete: unsafe fn(*mut BytecodeOperandsTest_IsScalableUnsignedByte_Test),
    pub SetUp: unsafe fn(*mut BytecodeOperandsTest_IsScalableUnsignedByte_Test),
    pub TearDown: unsafe fn(*mut BytecodeOperandsTest_IsScalableUnsignedByte_Test),
    pub TestBody: unsafe fn(*mut BytecodeOperandsTest_IsScalableUnsignedByte_Test),
    pub Setup:
        unsafe fn(*mut BytecodeOperandsTest_IsScalableUnsignedByte_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytecodeOperandsTest_IsScalableUnsignedByte_Test_VTABLE: rt::Const<(
    rt::VTable<BytecodeOperandsTest_IsScalableUnsignedByte_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeOperandsTest_IsScalableUnsignedByte_Test_vtable {
        destroy: BytecodeOperandsTest_IsScalableUnsignedByte_Test::dtor,
        delete: |p0| unsafe {
            BytecodeOperandsTest_IsScalableUnsignedByte_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BytecodeOperandsTest_IsScalableUnsignedByte_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BytecodeOperandsTest_IsScalableUnsignedByte_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const BytecodeOperandsTest_IsScalableUnsignedByte_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::check!(
            BytecodeOperands::IsScalableUnsignedByte(operand_type::kConstantPoolIndex),
            V8_Fatal,
            c"BytecodeOperands::IsScalableUnsignedByte(OperandType::kConstantPoolIndex)"
        );
        rt::check!(
            BytecodeOperands::IsScalableUnsignedByte(operand_type::kFeedbackSlot),
            V8_Fatal,
            c"BytecodeOperands::IsScalableUnsignedByte(OperandType::kFeedbackSlot)"
        );
        rt::check!(
            BytecodeOperands::IsScalableUnsignedByte(operand_type::kContextSlot),
            V8_Fatal,
            c"BytecodeOperands::IsScalableUnsignedByte(OperandType::kContextSlot)"
        );
        rt::check!(
            BytecodeOperands::IsScalableUnsignedByte(operand_type::kCoverageSlot),
            V8_Fatal,
            c"BytecodeOperands::IsScalableUnsignedByte(OperandType::kCoverageSlot)"
        );
        rt::check!(
            BytecodeOperands::IsScalableUnsignedByte(operand_type::kUImm),
            V8_Fatal,
            c"BytecodeOperands::IsScalableUnsignedByte(OperandType::kUImm)"
        );
        rt::check!(
            BytecodeOperands::IsScalableUnsignedByte(operand_type::kRegCount),
            V8_Fatal,
            c"BytecodeOperands::IsScalableUnsignedByte(OperandType::kRegCount)"
        );
        rt::check!(
            !BytecodeOperands::IsScalableUnsignedByte(operand_type::kNone),
            V8_Fatal,
            c"!BytecodeOperands::IsScalableUnsignedByte(OperandType::kNone)"
        );
        rt::check!(
            !BytecodeOperands::IsScalableUnsignedByte(operand_type::kReg),
            V8_Fatal,
            c"!BytecodeOperands::IsScalableUnsignedByte(OperandType::kReg)"
        );
        rt::check!(
            !BytecodeOperands::IsScalableUnsignedByte(operand_type::kRegList),
            V8_Fatal,
            c"!BytecodeOperands::IsScalableUnsignedByte(OperandType::kRegList)"
        );
        rt::check!(
            !BytecodeOperands::IsScalableUnsignedByte(operand_type::kRegPair),
            V8_Fatal,
            c"!BytecodeOperands::IsScalableUnsignedByte(OperandType::kRegPair)"
        );
        rt::check!(
            !BytecodeOperands::IsScalableUnsignedByte(operand_type::kRegOut),
            V8_Fatal,
            c"!BytecodeOperands::IsScalableUnsignedByte(OperandType::kRegOut)"
        );
        rt::check!(
            !BytecodeOperands::IsScalableUnsignedByte(operand_type::kRegOutList),
            V8_Fatal,
            c"!BytecodeOperands::IsScalableUnsignedByte(OperandType::kRegOutList)"
        );
        rt::check!(
            !BytecodeOperands::IsScalableUnsignedByte(operand_type::kRegOutPair),
            V8_Fatal,
            c"!BytecodeOperands::IsScalableUnsignedByte(OperandType::kRegOutPair)"
        );
        rt::check!(
            !BytecodeOperands::IsScalableUnsignedByte(operand_type::kRegOutTriple),
            V8_Fatal,
            c"!BytecodeOperands::IsScalableUnsignedByte(OperandType::kRegOutTriple)"
        );
        rt::check!(
            !BytecodeOperands::IsScalableUnsignedByte(operand_type::kRegInOut),
            V8_Fatal,
            c"!BytecodeOperands::IsScalableUnsignedByte(OperandType::kRegInOut)"
        );
        rt::check!(
            !BytecodeOperands::IsScalableUnsignedByte(operand_type::kImm),
            V8_Fatal,
            c"!BytecodeOperands::IsScalableUnsignedByte(OperandType::kImm)"
        );
        rt::check!(
            !BytecodeOperands::IsScalableUnsignedByte(operand_type::kFlag8),
            V8_Fatal,
            c"!BytecodeOperands::IsScalableUnsignedByte(OperandType::kFlag8)"
        );
        rt::check!(
            !BytecodeOperands::IsScalableUnsignedByte(operand_type::kFlag16),
            V8_Fatal,
            c"!BytecodeOperands::IsScalableUnsignedByte(OperandType::kFlag16)"
        );
        rt::check!(
            !BytecodeOperands::IsScalableUnsignedByte(operand_type::kIntrinsicId),
            V8_Fatal,
            c"!BytecodeOperands::IsScalableUnsignedByte(OperandType::kIntrinsicId)"
        );
        rt::check!(
            !BytecodeOperands::IsScalableUnsignedByte(operand_type::kRuntimeId),
            V8_Fatal,
            c"!BytecodeOperands::IsScalableUnsignedByte(OperandType::kRuntimeId)"
        );
        rt::check!(
            !BytecodeOperands::IsScalableUnsignedByte(operand_type::kNativeContextIndex),
            V8_Fatal,
            c"!BytecodeOperands::IsScalableUnsignedByte(OperandType::kNativeContextIndex)"
        );
        rt::check!(
            !BytecodeOperands::IsScalableUnsignedByte(operand_type::kAbortReason),
            V8_Fatal,
            c"!BytecodeOperands::IsScalableUnsignedByte(OperandType::kAbortReason)"
        );
        rt::check!(
            !BytecodeOperands::IsScalableUnsignedByte(operand_type::kEmbeddedFeedback),
            V8_Fatal,
            c"!BytecodeOperands::IsScalableUnsignedByte(OperandType::kEmbeddedFeedback)"
        );
    }
}

pub static BytecodeOperandsTest_IsScalableUnsignedByte_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BytecodeOperandsTest_IsScalableUnsignedByte_Test_test_info_() {
    *BytecodeOperandsTest_IsScalableUnsignedByte_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_56a1);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BytecodeOperandsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IsScalableUnsignedByte".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/interpreter/bytecode-operands-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    31,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/interpreter/bytecode-operands-unittest.cc".as_ptr(),
                31,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/interpreter/bytecode-operands-unittest.cc".as_ptr(),
                31,
            ),
            unique_ptr_56a1::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BytecodeOperandsTest_IsScalableUnsignedByte_Test>>(
                    TestFactoryImpl::<BytecodeOperandsTest_IsScalableUnsignedByte_Test>::internal_new_2aba8(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeOperandsTest_IsScalableUnsignedByte_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}
