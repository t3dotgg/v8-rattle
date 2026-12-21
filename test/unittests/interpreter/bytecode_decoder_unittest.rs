// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/interpreter/bytecode-decoder-unittest.cc

use std::ptr;
use crate::lib::iomanip::{print___iom_t6, setw};
use crate::lib::ios::{ios, ios_base};
use crate::lib::memory::{UniquePtrBytecodeDecoderTestDecodeBytecodeAndOperandsTest, allocator, make_unique};
use crate::lib::ostream::{print_i8, print_str};
use crate::lib::sstream::stringstream;
use crate::lib::string::string;
use crate::src::base::logging::v8_fatal;
use crate::src::common::globals::{AllocationType, SYSTEM_POINTER_SIZE};
use crate::src::execution::frame_constants::UnoptimizedFrameConstants;
use crate::src::interpreter::bytecode_decoder::BytecodeDecoder;
use crate::src::interpreter::bytecodes::Bytecode;
use crate::src::objects::contexts::ContextField;
use crate::src::runtime::runtime::FunctionId;
use crate::test_::shared::copies::src::base::logging::cmp_eq_impl_string_2;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_isolate_with_internal_isolate_mixin;
use crate::test_::unittests::test_utils::InternalTestWithIsolate;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeDecoderTestDecodeBytecodeAndOperandsTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(BytecodeDecoderTestDecodeBytecodeAndOperandsTest, base: InternalTestWithIsolate);

impl BytecodeDecoderTestDecodeBytecodeAndOperandsTest {
    pub unsafe fn test_body(&self) {
        let constant_pool = self.factory().new_trusted_fixed_array(2000, AllocationType::Trusted);
        let mut i: usize = 0;
        while i < rt::len(TEST_BODY_CASES.p()) {
            {
                // Generate reference string by prepending formatted bytes.
                rt::object!(expected_ss = stringstream::construct());
                rt::object!(default_format = ios::construct_with_sb(Ptr::null()));
                default_format.copyfmt(rt::virtual_base::<stringstream, ios>(expected_ss, -3));
                // Match format of BytecodeDecoder::Decode() for byte representations.
                rt::virtual_base::<stringstream, ios>(expected_ss, -3).fill_with_ch(b'0' as i8);
                rt::virtual_base::<stringstream, ios_base>(expected_ss, -3)
                    .flags_with_fmtfl(ios_base::RIGHT | ios_base::HEX);
                for b in 0..TEST_BODY_CASES.p().cast::<BytecodesAndResult>().add(i).length {
                    print_i8(
                        print___iom_t6(expected_ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), setw(2))
                            .shl_u32(
                                *TEST_BODY_CASES
                                    .p()
                                    .cast::<BytecodesAndResult>()
                                    .add(i)
                                    .bytecode
                                    .p()
                                    .cast::<u8>()
                                    .add(b) as u32,
                            ),
                        b' ' as i8,
                    );
                }
                rt::virtual_base::<stringstream, ios>(expected_ss, -3).copyfmt(default_format);
                print_str(
                    expected_ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                    TEST_BODY_CASES.p().cast::<BytecodesAndResult>().add(i).output,
                );
                // Generate decoded byte output.
                rt::object!(actual_ss = stringstream::construct());
                BytecodeDecoder::decode(
                    actual_ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                    TEST_BODY_CASES.p().cast::<BytecodesAndResult>().add(i).bytecode.p().cast(),
                    constant_pool.deref(),
                    true,
                );
                // Compare.
                let _cmp: bool = {
                    rt::object!(string, t = actual_ss.str());
                    rt::object!(string, t_2 = expected_ss.str());
                    cmp_eq_impl_string_2(t, t_2)
                };
                rt::check!(_cmp, v8_fatal, c"actual_ss.str() == expected_ss.str()");
            }
            i += 1;
        }
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BytecodeDecoderTest".p(), rt::zeroed!(allocator<i8>))).0), c"DecodeBytecodeAndOperands".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/bytecode-decoder-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 27)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/bytecode-decoder-unittest.cc".p(), 27), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/bytecode-decoder-unittest.cc".p(), 27), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBytecodeDecoderTestDecodeBytecodeAndOperandsTest>(TestFactoryImpl::<BytecodeDecoderTestDecodeBytecodeAndOperandsTest>::new_bytecode_decoder_test_decode_bytecode_and_operands_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodesAndResult {
    pub bytecode: [u8; 32],
    pub length: usize,
    pub output: Ptr<i8>,
}

pub static TEST_BODY_CASES: rt::Const<[BytecodesAndResult; 18]> = rt::Const::new([
    BytecodesAndResult {
        bytecode: rt::filled([Bytecode::LdaSmi as u8, 1], 0u8),
        length: 2,
        output: Ptr::new(c"            LdaSmi [1]".as_ptr()),
    },
    BytecodesAndResult {
        bytecode: rt::filled(
            [
                Bytecode::Wide as u8,
                Bytecode::LdaSmi as u8,
                (1000i32 >> (8i32 * 0)) as u8,
                (1000i32 >> (8i32 * 1)) as u8,
            ],
            0u8,
        ),
        length: 4,
        output: Ptr::new(c"      LdaSmi.Wide [1000]".as_ptr()),
    },
    BytecodesAndResult {
        bytecode: rt::filled(
            [
                Bytecode::ExtraWide as u8,
                Bytecode::LdaSmi as u8,
                (100000i32 >> (8i32 * 0)) as u8,
                (100000i32 >> (8i32 * 1)) as u8,
                (100000i32 >> (8i32 * 2)) as u8,
                (100000i32 >> (8i32 * 3)) as u8,
            ],
            0u8,
        ),
        length: 6,
        output: Ptr::new(c"LdaSmi.ExtraWide [100000]".as_ptr()),
    },
    BytecodesAndResult {
        bytecode: rt::filled([Bytecode::LdaSmi as u8, 255], 0u8),
        length: 2,
        output: Ptr::new(c"            LdaSmi [-1]".as_ptr()),
    },
    BytecodesAndResult {
        bytecode: rt::filled(
            [
                Bytecode::Wide as u8,
                Bytecode::LdaSmi as u8,
                (-1000i32 >> (8i32 * 0)) as u8,
                (-1000i32 >> (8i32 * 1)) as u8,
            ],
            0u8,
        ),
        length: 4,
        output: Ptr::new(c"      LdaSmi.Wide [-1000]".as_ptr()),
    },
    BytecodesAndResult {
        bytecode: rt::filled(
            [
                Bytecode::ExtraWide as u8,
                Bytecode::LdaSmi as u8,
                (-100000i32 >> (8i32 * 0)) as u8,
                (-100000i32 >> (8i32 * 1)) as u8,
                (-100000i32 >> (8i32 * 2)) as u8,
                (-100000i32 >> (8i32 * 3)) as u8,
            ],
            0u8,
        ),
        length: 6,
        output: Ptr::new(c"LdaSmi.ExtraWide [-100000]".as_ptr()),
    },
    BytecodesAndResult {
        bytecode: rt::filled(
            [Bytecode::Star as u8, (UnoptimizedFrameConstants::REGISTER_FILE_FROM_FP / SYSTEM_POINTER_SIZE - 5) as u8],
            0u8,
        ),
        length: 2,
        output: Ptr::new(c"            Star r5".as_ptr()),
    },
    BytecodesAndResult {
        bytecode: rt::filled(
            [
                Bytecode::Wide as u8,
                Bytecode::Star as u8,
                ((UnoptimizedFrameConstants::REGISTER_FILE_FROM_FP / SYSTEM_POINTER_SIZE - 136) >> (8i32 * 0)) as u8,
                ((UnoptimizedFrameConstants::REGISTER_FILE_FROM_FP / SYSTEM_POINTER_SIZE - 136) >> (8i32 * 1)) as u8,
            ],
            0u8,
        ),
        length: 4,
        output: Ptr::new(c"      Star.Wide r136".as_ptr()),
    },
    BytecodesAndResult {
        bytecode: rt::filled(
            [
                Bytecode::Wide as u8,
                Bytecode::CallAnyReceiver as u8,
                ((UnoptimizedFrameConstants::REGISTER_FILE_FROM_FP / SYSTEM_POINTER_SIZE - 134) >> (8i32 * 0)) as u8,
                ((UnoptimizedFrameConstants::REGISTER_FILE_FROM_FP / SYSTEM_POINTER_SIZE - 134) >> (8i32 * 1)) as u8,
                ((UnoptimizedFrameConstants::REGISTER_FILE_FROM_FP / SYSTEM_POINTER_SIZE - 135) >> (8i32 * 0)) as u8,
                ((UnoptimizedFrameConstants::REGISTER_FILE_FROM_FP / SYSTEM_POINTER_SIZE - 135) >> (8i32 * 1)) as u8,
                (10i32 >> (8i32 * 0)) as u8,
                (10i32 >> (8i32 * 1)) as u8,
                (177i32 >> (8i32 * 0)) as u8,
                (177i32 >> (8i32 * 1)) as u8,
            ],
            0u8,
        ),
        length: 10,
        output: Ptr::new(c"CallAnyReceiver.Wide r134, r135-r144, FBV[177]".as_ptr()),
    },
    BytecodesAndResult {
        bytecode: rt::filled(
            [
                Bytecode::ForInPrepare as u8,
                (UnoptimizedFrameConstants::REGISTER_FILE_FROM_FP / SYSTEM_POINTER_SIZE - 10) as u8,
                11,
            ],
            0u8,
        ),
        length: 3,
        output: Ptr::new(c"         ForInPrepare r10-r12, FBV[11]".as_ptr()),
    },
    BytecodesAndResult {
        bytecode: rt::filled(
            [
                Bytecode::CallRuntime as u8,
                (FunctionId::IsSmi as i32 >> (8i32 * 0)) as u8,
                (FunctionId::IsSmi as i32 >> (8i32 * 1)) as u8,
                (UnoptimizedFrameConstants::REGISTER_FILE_FROM_FP / SYSTEM_POINTER_SIZE - 0) as u8,
                0,
            ],
            0u8,
        ),
        length: 5,
        output: Ptr::new(c"   CallRuntime [IsSmi], r0-r0".as_ptr()),
    },
    BytecodesAndResult {
        bytecode: rt::filled([Bytecode::Ldar as u8, 4], 0u8),
        length: 2,
        output: Ptr::new(c"            Ldar a1".as_ptr()),
    },
    BytecodesAndResult {
        bytecode: rt::filled(
            [
                Bytecode::Wide as u8,
                Bytecode::CreateObjectLiteral as u8,
                (513i32 >> (8i32 * 0)) as u8,
                (513i32 >> (8i32 * 1)) as u8,
                (1027i32 >> (8i32 * 0)) as u8,
                (1027i32 >> (8i32 * 1)) as u8,
                165,
            ],
            0u8,
        ),
        length: 7,
        output: Ptr::new(c"CreateObjectLiteral.Wide [513:0], FBV[1027], #a5".as_ptr()),
    },
    BytecodesAndResult {
        bytecode: rt::filled(
            [
                Bytecode::ExtraWide as u8,
                Bytecode::JumpIfNull as u8,
                (123456789i32 >> (8i32 * 0)) as u8,
                (123456789i32 >> (8i32 * 1)) as u8,
                (123456789i32 >> (8i32 * 2)) as u8,
                (123456789i32 >> (8i32 * 3)) as u8,
            ],
            0u8,
        ),
        length: 6,
        output: Ptr::new(c"JumpIfNull.ExtraWide [123456789]".as_ptr()),
    },
    BytecodesAndResult {
        bytecode: rt::filled(
            [
                Bytecode::CallJSRuntime as u8,
                ContextField::BOOLEAN_FUNCTION_INDEX as u8,
                (UnoptimizedFrameConstants::REGISTER_FILE_FROM_FP / SYSTEM_POINTER_SIZE - 0) as u8,
                0,
            ],
            0u8,
        ),
        length: 4,
        output: Ptr::new(c"      CallJSRuntime [boolean_function], r0-r0".as_ptr()),
    },
    BytecodesAndResult {
        bytecode: rt::filled(
            [
                Bytecode::TestEqualStrict as u8,
                (UnoptimizedFrameConstants::REGISTER_FILE_FROM_FP / SYSTEM_POINTER_SIZE - 0) as u8,
                1,
            ],
            0u8,
        ),
        length: 3,
        output: Ptr::new(c"         TestEqualStrict r0, EmbeddedFeedback[Boolean]".as_ptr()),
    },
    BytecodesAndResult {
        bytecode: rt::filled(
            [
                Bytecode::Add as u8,
                (UnoptimizedFrameConstants::REGISTER_FILE_FROM_FP / SYSTEM_POINTER_SIZE - 0) as u8,
                1,
            ],
            0u8,
        ),
        length: 3,
        output: Ptr::new(c"         Add r0, EmbeddedFeedback[SignedSmall]".as_ptr()),
    },
    BytecodesAndResult {
        bytecode: rt::filled([Bytecode::Inc as u8, 1], 0u8),
        length: 2,
        output: Ptr::new(c"            Inc EmbeddedFeedback[SignedSmall]".as_ptr()),
    },
]);

impl BytecodeDecoderTestDecodeBytecodeAndOperandsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BYTECODE_DECODER_TEST_DECODE_BYTECODE_AND_OPERANDS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeDecoderTestDecodeBytecodeAndOperandsTestVtable {
    pub destroy: unsafe fn(*mut BytecodeDecoderTestDecodeBytecodeAndOperandsTest),
    pub delete: unsafe fn(*mut BytecodeDecoderTestDecodeBytecodeAndOperandsTest),
    pub set_up: unsafe fn(*mut BytecodeDecoderTestDecodeBytecodeAndOperandsTest),
    pub tear_down: unsafe fn(*mut BytecodeDecoderTestDecodeBytecodeAndOperandsTest),
    pub test_body: unsafe fn(*mut BytecodeDecoderTestDecodeBytecodeAndOperandsTest),
    pub setup: unsafe fn(*mut BytecodeDecoderTestDecodeBytecodeAndOperandsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTECODE_DECODER_TEST_DECODE_BYTECODE_AND_OPERANDS_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeDecoderTestDecodeBytecodeAndOperandsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BytecodeDecoderTestDecodeBytecodeAndOperandsTestVtable {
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
