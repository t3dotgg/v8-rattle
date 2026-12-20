// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/interpreter/bytecode-operands-unittest.cc

use crate::lib::memory::{
    UniquePtrBytecodeOperandsTestIsScalableSignedByteTest, UniquePtrBytecodeOperandsTestIsScalableUnsignedByteTest,
    allocator, make_unique,
};
use crate::lib::string::basic_string;
use crate::src::base::logging::v8_fatal;
use crate::src::interpreter::bytecode_operands::{BytecodeOperands, OperandType};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{get_test_type_id, make_and_register_test_info};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsTestIsScalableSignedByteTest {
    pub base: Test,
}

impl BytecodeOperandsTestIsScalableSignedByteTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::check!(
            BytecodeOperands::is_scalable_signed_byte(OperandType::Reg),
            v8_fatal,
            c"BytecodeOperands::IsScalableSignedByte(OperandType::kReg)"
        );
        rt::check!(
            BytecodeOperands::is_scalable_signed_byte(OperandType::RegList),
            v8_fatal,
            c"BytecodeOperands::IsScalableSignedByte(OperandType::kRegList)"
        );
        rt::check!(
            BytecodeOperands::is_scalable_signed_byte(OperandType::RegPair),
            v8_fatal,
            c"BytecodeOperands::IsScalableSignedByte(OperandType::kRegPair)"
        );
        rt::check!(
            BytecodeOperands::is_scalable_signed_byte(OperandType::RegOut),
            v8_fatal,
            c"BytecodeOperands::IsScalableSignedByte(OperandType::kRegOut)"
        );
        rt::check!(
            BytecodeOperands::is_scalable_signed_byte(OperandType::RegOutList),
            v8_fatal,
            c"BytecodeOperands::IsScalableSignedByte(OperandType::kRegOutList)"
        );
        rt::check!(
            BytecodeOperands::is_scalable_signed_byte(OperandType::RegOutPair),
            v8_fatal,
            c"BytecodeOperands::IsScalableSignedByte(OperandType::kRegOutPair)"
        );
        rt::check!(
            BytecodeOperands::is_scalable_signed_byte(OperandType::RegOutTriple),
            v8_fatal,
            c"BytecodeOperands::IsScalableSignedByte(OperandType::kRegOutTriple)"
        );
        rt::check!(
            BytecodeOperands::is_scalable_signed_byte(OperandType::RegInOut),
            v8_fatal,
            c"BytecodeOperands::IsScalableSignedByte(OperandType::kRegInOut)"
        );
        rt::check!(
            BytecodeOperands::is_scalable_signed_byte(OperandType::Imm),
            v8_fatal,
            c"BytecodeOperands::IsScalableSignedByte(OperandType::kImm)"
        );
        rt::check!(
            !BytecodeOperands::is_scalable_signed_byte(OperandType::None),
            v8_fatal,
            c"!BytecodeOperands::IsScalableSignedByte(OperandType::kNone)"
        );
        rt::check!(
            !BytecodeOperands::is_scalable_signed_byte(OperandType::Flag8),
            v8_fatal,
            c"!BytecodeOperands::IsScalableSignedByte(OperandType::kFlag8)"
        );
        rt::check!(
            !BytecodeOperands::is_scalable_signed_byte(OperandType::Flag16),
            v8_fatal,
            c"!BytecodeOperands::IsScalableSignedByte(OperandType::kFlag16)"
        );
        rt::check!(
            !BytecodeOperands::is_scalable_signed_byte(OperandType::IntrinsicId),
            v8_fatal,
            c"!BytecodeOperands::IsScalableSignedByte(OperandType::kIntrinsicId)"
        );
        rt::check!(
            !BytecodeOperands::is_scalable_signed_byte(OperandType::RuntimeId),
            v8_fatal,
            c"!BytecodeOperands::IsScalableSignedByte(OperandType::kRuntimeId)"
        );
        rt::check!(
            !BytecodeOperands::is_scalable_signed_byte(OperandType::NativeContextIndex),
            v8_fatal,
            c"!BytecodeOperands::IsScalableSignedByte(OperandType::kNativeContextIndex)"
        );
        rt::check!(
            !BytecodeOperands::is_scalable_signed_byte(OperandType::AbortReason),
            v8_fatal,
            c"!BytecodeOperands::IsScalableSignedByte(OperandType::kAbortReason)"
        );
        rt::check!(
            !BytecodeOperands::is_scalable_signed_byte(OperandType::EmbeddedFeedback),
            v8_fatal,
            c"!BytecodeOperands::IsScalableSignedByte(OperandType::kEmbeddedFeedback)"
        );
        rt::check!(
            !BytecodeOperands::is_scalable_signed_byte(OperandType::ConstantPoolIndex),
            v8_fatal,
            c"!BytecodeOperands::IsScalableSignedByte(OperandType::kConstantPoolIndex)"
        );
        rt::check!(
            !BytecodeOperands::is_scalable_signed_byte(OperandType::FeedbackSlot),
            v8_fatal,
            c"!BytecodeOperands::IsScalableSignedByte(OperandType::kFeedbackSlot)"
        );
        rt::check!(
            !BytecodeOperands::is_scalable_signed_byte(OperandType::ContextSlot),
            v8_fatal,
            c"!BytecodeOperands::IsScalableSignedByte(OperandType::kContextSlot)"
        );
        rt::check!(
            !BytecodeOperands::is_scalable_signed_byte(OperandType::CoverageSlot),
            v8_fatal,
            c"!BytecodeOperands::IsScalableSignedByte(OperandType::kCoverageSlot)"
        );
        rt::check!(
            !BytecodeOperands::is_scalable_signed_byte(OperandType::UImm),
            v8_fatal,
            c"!BytecodeOperands::IsScalableSignedByte(OperandType::kUImm)"
        );
        rt::check!(
            !BytecodeOperands::is_scalable_signed_byte(OperandType::RegCount),
            v8_fatal,
            c"!BytecodeOperands::IsScalableSignedByte(OperandType::kRegCount)"
        );
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBytecodeOperandsTestIsScalableSignedByteTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BytecodeOperandsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IsScalableSignedByte".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/interpreter/bytecode-operands-unittest.cc".as_ptr(),
                17,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/interpreter/bytecode-operands-unittest.cc".as_ptr(),
                17,
            ),
            UniquePtrBytecodeOperandsTestIsScalableSignedByteTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BytecodeOperandsTestIsScalableSignedByteTest>>(TestFactoryImplVtable::<BytecodeOperandsTestIsScalableSignedByteTest>::new_bytecode_operands_test_is_scalable_signed_byte_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeOperandsTestIsScalableSignedByteTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const BYTECODE_OPERANDS_TEST_IS_SCALABLE_SIGNED_BYTE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsTestIsScalableSignedByteTestVtable {
    pub destroy: unsafe fn(*mut BytecodeOperandsTestIsScalableSignedByteTest),
    pub delete: unsafe fn(*mut BytecodeOperandsTestIsScalableSignedByteTest),
    pub set_up: unsafe fn(*mut BytecodeOperandsTestIsScalableSignedByteTest),
    pub tear_down: unsafe fn(*mut BytecodeOperandsTestIsScalableSignedByteTest),
    pub test_body: unsafe fn(*mut BytecodeOperandsTestIsScalableSignedByteTest),
    pub setup: unsafe fn(*mut BytecodeOperandsTestIsScalableSignedByteTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTECODE_OPERANDS_TEST_IS_SCALABLE_SIGNED_BYTE_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeOperandsTestIsScalableSignedByteTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeOperandsTestIsScalableSignedByteTestVtable {
        destroy: BytecodeOperandsTestIsScalableSignedByteTest::destroy,
        delete: |p0| unsafe {
            BytecodeOperandsTestIsScalableSignedByteTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BytecodeOperandsTestIsScalableSignedByteTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsTestIsScalableUnsignedByteTest {
    pub base: Test,
}

impl BytecodeOperandsTestIsScalableUnsignedByteTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::check!(
            BytecodeOperands::is_scalable_unsigned_byte(OperandType::ConstantPoolIndex),
            v8_fatal,
            c"BytecodeOperands::IsScalableUnsignedByte(OperandType::kConstantPoolIndex)"
        );
        rt::check!(
            BytecodeOperands::is_scalable_unsigned_byte(OperandType::FeedbackSlot),
            v8_fatal,
            c"BytecodeOperands::IsScalableUnsignedByte(OperandType::kFeedbackSlot)"
        );
        rt::check!(
            BytecodeOperands::is_scalable_unsigned_byte(OperandType::ContextSlot),
            v8_fatal,
            c"BytecodeOperands::IsScalableUnsignedByte(OperandType::kContextSlot)"
        );
        rt::check!(
            BytecodeOperands::is_scalable_unsigned_byte(OperandType::CoverageSlot),
            v8_fatal,
            c"BytecodeOperands::IsScalableUnsignedByte(OperandType::kCoverageSlot)"
        );
        rt::check!(
            BytecodeOperands::is_scalable_unsigned_byte(OperandType::UImm),
            v8_fatal,
            c"BytecodeOperands::IsScalableUnsignedByte(OperandType::kUImm)"
        );
        rt::check!(
            BytecodeOperands::is_scalable_unsigned_byte(OperandType::RegCount),
            v8_fatal,
            c"BytecodeOperands::IsScalableUnsignedByte(OperandType::kRegCount)"
        );
        rt::check!(
            !BytecodeOperands::is_scalable_unsigned_byte(OperandType::None),
            v8_fatal,
            c"!BytecodeOperands::IsScalableUnsignedByte(OperandType::kNone)"
        );
        rt::check!(
            !BytecodeOperands::is_scalable_unsigned_byte(OperandType::Reg),
            v8_fatal,
            c"!BytecodeOperands::IsScalableUnsignedByte(OperandType::kReg)"
        );
        rt::check!(
            !BytecodeOperands::is_scalable_unsigned_byte(OperandType::RegList),
            v8_fatal,
            c"!BytecodeOperands::IsScalableUnsignedByte(OperandType::kRegList)"
        );
        rt::check!(
            !BytecodeOperands::is_scalable_unsigned_byte(OperandType::RegPair),
            v8_fatal,
            c"!BytecodeOperands::IsScalableUnsignedByte(OperandType::kRegPair)"
        );
        rt::check!(
            !BytecodeOperands::is_scalable_unsigned_byte(OperandType::RegOut),
            v8_fatal,
            c"!BytecodeOperands::IsScalableUnsignedByte(OperandType::kRegOut)"
        );
        rt::check!(
            !BytecodeOperands::is_scalable_unsigned_byte(OperandType::RegOutList),
            v8_fatal,
            c"!BytecodeOperands::IsScalableUnsignedByte(OperandType::kRegOutList)"
        );
        rt::check!(
            !BytecodeOperands::is_scalable_unsigned_byte(OperandType::RegOutPair),
            v8_fatal,
            c"!BytecodeOperands::IsScalableUnsignedByte(OperandType::kRegOutPair)"
        );
        rt::check!(
            !BytecodeOperands::is_scalable_unsigned_byte(OperandType::RegOutTriple),
            v8_fatal,
            c"!BytecodeOperands::IsScalableUnsignedByte(OperandType::kRegOutTriple)"
        );
        rt::check!(
            !BytecodeOperands::is_scalable_unsigned_byte(OperandType::RegInOut),
            v8_fatal,
            c"!BytecodeOperands::IsScalableUnsignedByte(OperandType::kRegInOut)"
        );
        rt::check!(
            !BytecodeOperands::is_scalable_unsigned_byte(OperandType::Imm),
            v8_fatal,
            c"!BytecodeOperands::IsScalableUnsignedByte(OperandType::kImm)"
        );
        rt::check!(
            !BytecodeOperands::is_scalable_unsigned_byte(OperandType::Flag8),
            v8_fatal,
            c"!BytecodeOperands::IsScalableUnsignedByte(OperandType::kFlag8)"
        );
        rt::check!(
            !BytecodeOperands::is_scalable_unsigned_byte(OperandType::Flag16),
            v8_fatal,
            c"!BytecodeOperands::IsScalableUnsignedByte(OperandType::kFlag16)"
        );
        rt::check!(
            !BytecodeOperands::is_scalable_unsigned_byte(OperandType::IntrinsicId),
            v8_fatal,
            c"!BytecodeOperands::IsScalableUnsignedByte(OperandType::kIntrinsicId)"
        );
        rt::check!(
            !BytecodeOperands::is_scalable_unsigned_byte(OperandType::RuntimeId),
            v8_fatal,
            c"!BytecodeOperands::IsScalableUnsignedByte(OperandType::kRuntimeId)"
        );
        rt::check!(
            !BytecodeOperands::is_scalable_unsigned_byte(OperandType::NativeContextIndex),
            v8_fatal,
            c"!BytecodeOperands::IsScalableUnsignedByte(OperandType::kNativeContextIndex)"
        );
        rt::check!(
            !BytecodeOperands::is_scalable_unsigned_byte(OperandType::AbortReason),
            v8_fatal,
            c"!BytecodeOperands::IsScalableUnsignedByte(OperandType::kAbortReason)"
        );
        rt::check!(
            !BytecodeOperands::is_scalable_unsigned_byte(OperandType::EmbeddedFeedback),
            v8_fatal,
            c"!BytecodeOperands::IsScalableUnsignedByte(OperandType::kEmbeddedFeedback)"
        );
    }
}

pub static BYTECODE_OPERANDS_TEST_IS_SCALABLE_UNSIGNED_BYTE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_bytecode_operands_test_is_scalable_unsigned_byte_test_test_info() {
    *BYTECODE_OPERANDS_TEST_IS_SCALABLE_UNSIGNED_BYTE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBytecodeOperandsTestIsScalableUnsignedByteTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BytecodeOperandsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IsScalableUnsignedByte".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/interpreter/bytecode-operands-unittest.cc".as_ptr(),
                31,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/interpreter/bytecode-operands-unittest.cc".as_ptr(),
                31,
            ),
            UniquePtrBytecodeOperandsTestIsScalableUnsignedByteTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BytecodeOperandsTestIsScalableUnsignedByteTest>>(TestFactoryImplVtable::<BytecodeOperandsTestIsScalableUnsignedByteTest>::new_bytecode_operands_test_is_scalable_unsigned_byte_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeOperandsTestIsScalableUnsignedByteTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const BYTECODE_OPERANDS_TEST_IS_SCALABLE_UNSIGNED_BYTE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsTestIsScalableUnsignedByteTestVtable {
    pub destroy: unsafe fn(*mut BytecodeOperandsTestIsScalableUnsignedByteTest),
    pub delete: unsafe fn(*mut BytecodeOperandsTestIsScalableUnsignedByteTest),
    pub set_up: unsafe fn(*mut BytecodeOperandsTestIsScalableUnsignedByteTest),
    pub tear_down: unsafe fn(*mut BytecodeOperandsTestIsScalableUnsignedByteTest),
    pub test_body: unsafe fn(*mut BytecodeOperandsTestIsScalableUnsignedByteTest),
    pub setup: unsafe fn(*mut BytecodeOperandsTestIsScalableUnsignedByteTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTECODE_OPERANDS_TEST_IS_SCALABLE_UNSIGNED_BYTE_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeOperandsTestIsScalableUnsignedByteTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeOperandsTestIsScalableUnsignedByteTestVtable {
        destroy: BytecodeOperandsTestIsScalableUnsignedByteTest::destroy,
        delete: |p0| unsafe {
            BytecodeOperandsTestIsScalableUnsignedByteTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BytecodeOperandsTestIsScalableUnsignedByteTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
