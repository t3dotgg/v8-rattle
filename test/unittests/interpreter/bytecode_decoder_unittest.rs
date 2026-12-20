// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/interpreter/bytecode-decoder-unittest.cc

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8, op_shl_char_traits_i8_i8_ptr, ostream};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{__Cr_unique_ptr_f187_8f187, make_unique_T_712};
use crate::lib::iomanip::{op_shl_i8_char_traits_i8, setw};
use crate::lib::ios::{ios, ios_base};
use crate::lib::sstream::stringstream;
use crate::lib::streambuf::streambuf;
use crate::lib::string::string;
use crate::src::base::logging::V8_Fatal;
use crate::src::common::globals::{allocation_type, kSystemPointerSize};
use crate::src::execution::frame_constants::UnoptimizedFrameConstants;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::interpreter::bytecode_decoder::BytecodeDecoder;
use crate::src::interpreter::bytecodes::bytecode;
use crate::src::objects::contexts::Context;
use crate::src::runtime::runtime::Runtime;
use crate::test_::shared::copies::src::base::logging::CmpEQImpl_string_ref_string_ref;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::internal_GetTypeId_TestWithIsolate_417_06a64;
use crate::test_::unittests::test_utils::{
    WithDefaultPlatformMixin, WithInternalIsolateMixin, WithIsolateMixin_TestWithPlatform, WithIsolateScopeMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver_TestWithIsolate, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeDecoderTest_DecodeBytecodeAndOperands_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeDecoderTest_DecodeBytecodeAndOperands_Test_vtable {
    pub destroy: unsafe fn(*mut BytecodeDecoderTest_DecodeBytecodeAndOperands_Test),
    pub delete: unsafe fn(*mut BytecodeDecoderTest_DecodeBytecodeAndOperands_Test),
    pub SetUp: unsafe fn(*mut BytecodeDecoderTest_DecodeBytecodeAndOperands_Test),
    pub TearDown: unsafe fn(*mut BytecodeDecoderTest_DecodeBytecodeAndOperands_Test),
    pub TestBody: unsafe fn(*mut BytecodeDecoderTest_DecodeBytecodeAndOperands_Test),
    pub Setup:
        unsafe fn(*mut BytecodeDecoderTest_DecodeBytecodeAndOperands_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytecodeDecoderTest_DecodeBytecodeAndOperands_Test_VTABLE: rt::Const<(
    rt::VTable<BytecodeDecoderTest_DecodeBytecodeAndOperands_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeDecoderTest_DecodeBytecodeAndOperands_Test_vtable {
        destroy: BytecodeDecoderTest_DecodeBytecodeAndOperands_Test::dtor,
        delete: |p0| unsafe {
            BytecodeDecoderTest_DecodeBytecodeAndOperands_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BytecodeDecoderTest_DecodeBytecodeAndOperands_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BytecodeDecoderTest_DecodeBytecodeAndOperands_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const BytecodeDecoderTest_DecodeBytecodeAndOperands_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let constant_pool = FactoryBase::<Factory>::internal_NewTrustedFixedArray_u32_AllocationType_26428(
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::factory::<
                WithDefaultPlatformMixin<Test>,
            >(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
            ) as *mut FactoryBase<Factory>,
            2000,
            allocation_type::kTrusted,
        );
        let mut i: usize = 0;
        while i < rt::len(BytecodeDecoderTest_DecodeBytecodeAndOperands_Test_TestBody_cases.p()) {
            {
                // Generate reference string by prepending formatted bytes.
                rt::local!(expected_ss, stringstream);
                stringstream::ctor(expected_ss);
                let _expected_ss = rt::guard(expected_ss);
                rt::local!(default_format, ios);
                ios::ctor_streambuf_ptr(default_format, std::ptr::null_mut::<streambuf>());
                let _default_format = rt::guard(default_format);
                ios::copyfmt(default_format, rt::virtual_base_const::<stringstream, ios>(expected_ss, -3));
                // Match format of BytecodeDecoder::Decode() for byte representations.
                ios::fill(rt::virtual_base::<stringstream, ios>(expected_ss, -3), b'0' as i8);
                ios_base::flags(
                    rt::virtual_base::<stringstream, ios_base>(expected_ss, -3),
                    ios_base::right | ios_base::hex,
                );
                for b in 0..(*(BytecodeDecoderTest_DecodeBytecodeAndOperands_Test_TestBody_cases.p()
                    as *const BytecodeDecoderTest_DecodeBytecodeAndOperands_Test_TestBody_BytecodesAndResult)
                    .add(i))
                .length
                {
                    op_shl_char_traits_i8(ostream::op_shl_u32(op_shl_i8_char_traits_i8((expected_ss as *mut u8).add(16) as *mut ostream, setw(2)), *(&raw const (*(BytecodeDecoderTest_DecodeBytecodeAndOperands_Test_TestBody_cases.p() as *const BytecodeDecoderTest_DecodeBytecodeAndOperands_Test_TestBody_BytecodesAndResult).add(i)).bytecode as *const u8).add(b) as u32), b' ' as i8);
                }
                ios::copyfmt(rt::virtual_base::<stringstream, ios>(expected_ss, -3), default_format);
                op_shl_char_traits_i8_i8_ptr(
                    (expected_ss as *mut u8).add(16) as *mut ostream,
                    (*(BytecodeDecoderTest_DecodeBytecodeAndOperands_Test_TestBody_cases.p()
                        as *const BytecodeDecoderTest_DecodeBytecodeAndOperands_Test_TestBody_BytecodesAndResult)
                        .add(i))
                    .output,
                );
                // Generate decoded byte output.
                rt::local!(actual_ss, stringstream);
                stringstream::ctor(actual_ss);
                let _actual_ss = rt::guard(actual_ss);
                BytecodeDecoder::Decode(
                    (actual_ss as *mut u8).add(16) as *mut ostream,
                    &raw const (*(BytecodeDecoderTest_DecodeBytecodeAndOperands_Test_TestBody_cases.p()
                        as *const BytecodeDecoderTest_DecodeBytecodeAndOperands_Test_TestBody_BytecodesAndResult)
                        .add(i))
                    .bytecode as *const u8,
                    constant_pool.internal_op_deref_const_a21ff(),
                    true,
                );
                // Compare.
                let _cmp: bool = {
                    rt::temp!(t_1, string);
                    rt::temp!(t_2, string);
                    stringstream::str__const(t_1.p(), actual_ss);
                    CmpEQImpl_string_ref_string_ref(t_1.live(), {
                        stringstream::str__const(t_2.p(), expected_ss);
                        t_2.live()
                    })
                };
                rt::check!(_cmp, V8_Fatal, c"actual_ss.str() == expected_ss.str()");
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static BytecodeDecoderTest_DecodeBytecodeAndOperands_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BytecodeDecoderTest_DecodeBytecodeAndOperands_Test_test_info_() {
    *BytecodeDecoderTest_DecodeBytecodeAndOperands_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_f187_8f187);
        string::ctor_0(t_1.p(), c"BytecodeDecoderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DecodeBytecodeAndOperands".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/interpreter/bytecode-decoder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    27,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/interpreter/bytecode-decoder-unittest.cc".as_ptr(),
                27,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/interpreter/bytecode-decoder-unittest.cc".as_ptr(),
                27,
            ),
            __Cr_unique_ptr_f187_8f187::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BytecodeDecoderTest_DecodeBytecodeAndOperands_Test>>(
                    TestFactoryImpl::<BytecodeDecoderTest_DecodeBytecodeAndOperands_Test>::internal_new_599de(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeDecoderTest_DecodeBytecodeAndOperands_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeDecoderTest_DecodeBytecodeAndOperands_Test_TestBody_BytecodesAndResult {
    pub bytecode: [u8; 32],
    pub length: usize,
    pub output: *const i8,
}

pub static BytecodeDecoderTest_DecodeBytecodeAndOperands_Test_TestBody_cases: rt::Const<
    [BytecodeDecoderTest_DecodeBytecodeAndOperands_Test_TestBody_BytecodesAndResult; 18],
> = rt::Const::new([
    BytecodeDecoderTest_DecodeBytecodeAndOperands_Test_TestBody_BytecodesAndResult {
        bytecode: rt::filled([bytecode::kLdaSmi, 1], 0u8),
        length: 2,
        output: c"            LdaSmi [1]".as_ptr(),
    },
    BytecodeDecoderTest_DecodeBytecodeAndOperands_Test_TestBody_BytecodesAndResult {
        bytecode: rt::filled(
            [bytecode::kWide, bytecode::kLdaSmi, (1000i32 >> (8i32 * 0)) as u8, (1000i32 >> (8i32 * 1)) as u8],
            0u8,
        ),
        length: 4,
        output: c"      LdaSmi.Wide [1000]".as_ptr(),
    },
    BytecodeDecoderTest_DecodeBytecodeAndOperands_Test_TestBody_BytecodesAndResult {
        bytecode: rt::filled(
            [
                bytecode::kExtraWide,
                bytecode::kLdaSmi,
                (100000i32 >> (8i32 * 0)) as u8,
                (100000i32 >> (8i32 * 1)) as u8,
                (100000i32 >> (8i32 * 2)) as u8,
                (100000i32 >> (8i32 * 3)) as u8,
            ],
            0u8,
        ),
        length: 6,
        output: c"LdaSmi.ExtraWide [100000]".as_ptr(),
    },
    BytecodeDecoderTest_DecodeBytecodeAndOperands_Test_TestBody_BytecodesAndResult {
        bytecode: rt::filled([bytecode::kLdaSmi, 255], 0u8),
        length: 2,
        output: c"            LdaSmi [-1]".as_ptr(),
    },
    BytecodeDecoderTest_DecodeBytecodeAndOperands_Test_TestBody_BytecodesAndResult {
        bytecode: rt::filled(
            [bytecode::kWide, bytecode::kLdaSmi, (-1000i32 >> (8i32 * 0)) as u8, (-1000i32 >> (8i32 * 1)) as u8],
            0u8,
        ),
        length: 4,
        output: c"      LdaSmi.Wide [-1000]".as_ptr(),
    },
    BytecodeDecoderTest_DecodeBytecodeAndOperands_Test_TestBody_BytecodesAndResult {
        bytecode: rt::filled(
            [
                bytecode::kExtraWide,
                bytecode::kLdaSmi,
                (-100000i32 >> (8i32 * 0)) as u8,
                (-100000i32 >> (8i32 * 1)) as u8,
                (-100000i32 >> (8i32 * 2)) as u8,
                (-100000i32 >> (8i32 * 3)) as u8,
            ],
            0u8,
        ),
        length: 6,
        output: c"LdaSmi.ExtraWide [-100000]".as_ptr(),
    },
    BytecodeDecoderTest_DecodeBytecodeAndOperands_Test_TestBody_BytecodesAndResult {
        bytecode: rt::filled(
            [bytecode::kStar, (UnoptimizedFrameConstants::kRegisterFileFromFp / kSystemPointerSize - 5) as u8],
            0u8,
        ),
        length: 2,
        output: c"            Star r5".as_ptr(),
    },
    BytecodeDecoderTest_DecodeBytecodeAndOperands_Test_TestBody_BytecodesAndResult {
        bytecode: rt::filled(
            [
                bytecode::kWide,
                bytecode::kStar,
                ((UnoptimizedFrameConstants::kRegisterFileFromFp / kSystemPointerSize - 136) >> (8i32 * 0)) as u8,
                ((UnoptimizedFrameConstants::kRegisterFileFromFp / kSystemPointerSize - 136) >> (8i32 * 1)) as u8,
            ],
            0u8,
        ),
        length: 4,
        output: c"      Star.Wide r136".as_ptr(),
    },
    BytecodeDecoderTest_DecodeBytecodeAndOperands_Test_TestBody_BytecodesAndResult {
        bytecode: rt::filled(
            [
                bytecode::kWide,
                bytecode::kCallAnyReceiver,
                ((UnoptimizedFrameConstants::kRegisterFileFromFp / kSystemPointerSize - 134) >> (8i32 * 0)) as u8,
                ((UnoptimizedFrameConstants::kRegisterFileFromFp / kSystemPointerSize - 134) >> (8i32 * 1)) as u8,
                ((UnoptimizedFrameConstants::kRegisterFileFromFp / kSystemPointerSize - 135) >> (8i32 * 0)) as u8,
                ((UnoptimizedFrameConstants::kRegisterFileFromFp / kSystemPointerSize - 135) >> (8i32 * 1)) as u8,
                (10i32 >> (8i32 * 0)) as u8,
                (10i32 >> (8i32 * 1)) as u8,
                (177i32 >> (8i32 * 0)) as u8,
                (177i32 >> (8i32 * 1)) as u8,
            ],
            0u8,
        ),
        length: 10,
        output: c"CallAnyReceiver.Wide r134, r135-r144, FBV[177]".as_ptr(),
    },
    BytecodeDecoderTest_DecodeBytecodeAndOperands_Test_TestBody_BytecodesAndResult {
        bytecode: rt::filled(
            [
                bytecode::kForInPrepare,
                (UnoptimizedFrameConstants::kRegisterFileFromFp / kSystemPointerSize - 10) as u8,
                11,
            ],
            0u8,
        ),
        length: 3,
        output: c"         ForInPrepare r10-r12, FBV[11]".as_ptr(),
    },
    BytecodeDecoderTest_DecodeBytecodeAndOperands_Test_TestBody_BytecodesAndResult {
        bytecode: rt::filled(
            [
                bytecode::kCallRuntime,
                (Runtime::kIsSmi >> (8i32 * 0)) as u8,
                (Runtime::kIsSmi >> (8i32 * 1)) as u8,
                (UnoptimizedFrameConstants::kRegisterFileFromFp / kSystemPointerSize - 0) as u8,
                0,
            ],
            0u8,
        ),
        length: 5,
        output: c"   CallRuntime [IsSmi], r0-r0".as_ptr(),
    },
    BytecodeDecoderTest_DecodeBytecodeAndOperands_Test_TestBody_BytecodesAndResult {
        bytecode: rt::filled([bytecode::kLdar, 4], 0u8),
        length: 2,
        output: c"            Ldar a1".as_ptr(),
    },
    BytecodeDecoderTest_DecodeBytecodeAndOperands_Test_TestBody_BytecodesAndResult {
        bytecode: rt::filled(
            [
                bytecode::kWide,
                bytecode::kCreateObjectLiteral,
                (513i32 >> (8i32 * 0)) as u8,
                (513i32 >> (8i32 * 1)) as u8,
                (1027i32 >> (8i32 * 0)) as u8,
                (1027i32 >> (8i32 * 1)) as u8,
                165,
            ],
            0u8,
        ),
        length: 7,
        output: c"CreateObjectLiteral.Wide [513:0], FBV[1027], #a5".as_ptr(),
    },
    BytecodeDecoderTest_DecodeBytecodeAndOperands_Test_TestBody_BytecodesAndResult {
        bytecode: rt::filled(
            [
                bytecode::kExtraWide,
                bytecode::kJumpIfNull,
                (123456789i32 >> (8i32 * 0)) as u8,
                (123456789i32 >> (8i32 * 1)) as u8,
                (123456789i32 >> (8i32 * 2)) as u8,
                (123456789i32 >> (8i32 * 3)) as u8,
            ],
            0u8,
        ),
        length: 6,
        output: c"JumpIfNull.ExtraWide [123456789]".as_ptr(),
    },
    BytecodeDecoderTest_DecodeBytecodeAndOperands_Test_TestBody_BytecodesAndResult {
        bytecode: rt::filled(
            [
                bytecode::kCallJSRuntime,
                Context::BOOLEAN_FUNCTION_INDEX as u8,
                (UnoptimizedFrameConstants::kRegisterFileFromFp / kSystemPointerSize - 0) as u8,
                0,
            ],
            0u8,
        ),
        length: 4,
        output: c"      CallJSRuntime [boolean_function], r0-r0".as_ptr(),
    },
    BytecodeDecoderTest_DecodeBytecodeAndOperands_Test_TestBody_BytecodesAndResult {
        bytecode: rt::filled(
            [
                bytecode::kTestEqualStrict,
                (UnoptimizedFrameConstants::kRegisterFileFromFp / kSystemPointerSize - 0) as u8,
                1,
            ],
            0u8,
        ),
        length: 3,
        output: c"         TestEqualStrict r0, EmbeddedFeedback[Boolean]".as_ptr(),
    },
    BytecodeDecoderTest_DecodeBytecodeAndOperands_Test_TestBody_BytecodesAndResult {
        bytecode: rt::filled(
            [bytecode::kAdd, (UnoptimizedFrameConstants::kRegisterFileFromFp / kSystemPointerSize - 0) as u8, 1],
            0u8,
        ),
        length: 3,
        output: c"         Add r0, EmbeddedFeedback[SignedSmall]".as_ptr(),
    },
    BytecodeDecoderTest_DecodeBytecodeAndOperands_Test_TestBody_BytecodesAndResult {
        bytecode: rt::filled([bytecode::kInc, 1], 0u8),
        length: 2,
        output: c"            Inc EmbeddedFeedback[SignedSmall]".as_ptr(),
    },
]);
