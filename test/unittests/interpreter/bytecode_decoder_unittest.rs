// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/interpreter/bytecode-decoder-unittest.cc

use crate::lib::iomanip::{print___iom_t6, setw};
use crate::lib::ios::{basic_ios, ios_base};
use crate::lib::memory::{UniquePtrBytecodeDecoderTestDecodeBytecodeAndOperandsTest, allocator, make_unique};
use crate::lib::ostream::{basic_ostream, print_i8, print_str};
use crate::lib::sstream::basic_stringstream;
use crate::lib::streambuf::basic_streambuf;
use crate::lib::string::basic_string;
use crate::src::base::logging::v8_fatal;
use crate::src::common::globals::{AllocationType, SYSTEM_POINTER_SIZE};
use crate::src::execution::frame_constants::UnoptimizedFrameConstants;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::interpreter::bytecode_decoder::BytecodeDecoder;
use crate::src::interpreter::bytecodes::Bytecode;
use crate::src::objects::contexts::ContextField;
use crate::src::runtime::runtime::FunctionId;
use crate::test_::shared::copies::src::base::logging::cmp_eq_impl_string_2;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_isolate_with_internal_isolate_mixin;
use crate::test_::unittests::test_utils::{
    WithInternalIsolateMixin, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
    WithIsolateScopeMixinVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolverTestWithIsolate, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeDecoderTestDecodeBytecodeAndOperandsTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl BytecodeDecoderTestDecodeBytecodeAndOperandsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let constant_pool = FactoryBase::<Factory>::new_trusted_fixed_array(
            WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::factory(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ) as *mut FactoryBase<Factory>,
            2000,
            AllocationType::Trusted,
        );
        let mut i: usize = 0;
        while i < rt::len(TEST_BODY_CASES.p()) {
            {
                // Generate reference string by prepending formatted bytes.
                rt::object!(expected_ss = basic_stringstream::construct());
                rt::object!(default_format = basic_ios::construct_with_sb(std::ptr::null_mut::<basic_streambuf>()));
                basic_ios::copyfmt(
                    default_format,
                    rt::virtual_base_const::<basic_stringstream, basic_ios>(expected_ss, -3),
                );
                // Match format of BytecodeDecoder::Decode() for byte representations.
                basic_ios::fill_with_ch(rt::virtual_base::<basic_stringstream, basic_ios>(expected_ss, -3), b'0' as i8);
                ios_base::flags_with_fmtfl(
                    rt::virtual_base::<basic_stringstream, ios_base>(expected_ss, -3),
                    ios_base::RIGHT | ios_base::HEX,
                );
                for b in 0..(*(TEST_BODY_CASES.p() as *const BytecodesAndResult).add(i)).length {
                    print_i8(
                        basic_ostream::shl_u32(
                            print___iom_t6(
                                (expected_ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                                    as *mut basic_ostream,
                                setw(2),
                            ),
                            *(&raw const (*(TEST_BODY_CASES.p() as *const BytecodesAndResult).add(i)).bytecode
                                as *const u8)
                                .add(b) as u32,
                        ),
                        b' ' as i8,
                    );
                }
                basic_ios::copyfmt(rt::virtual_base::<basic_stringstream, basic_ios>(expected_ss, -3), default_format);
                print_str(
                    (expected_ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                    (*(TEST_BODY_CASES.p() as *const BytecodesAndResult).add(i)).output,
                );
                // Generate decoded byte output.
                rt::object!(actual_ss = basic_stringstream::construct());
                BytecodeDecoder::decode(
                    (actual_ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                    &raw const (*(TEST_BODY_CASES.p() as *const BytecodesAndResult).add(i)).bytecode as *const u8,
                    constant_pool.deref(),
                    true,
                );
                // Compare.
                let _cmp: bool = {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    basic_stringstream::str(t.p(), actual_ss);
                    cmp_eq_impl_string_2(t.live(), {
                        basic_stringstream::str(t_2.p(), expected_ss);
                        t_2.live()
                    })
                };
                rt::check!(_cmp, v8_fatal, c"actual_ss.str() == expected_ss.str()");
            }
            i += 1;
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBytecodeDecoderTestDecodeBytecodeAndOperandsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BytecodeDecoderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DecodeBytecodeAndOperands".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/interpreter/bytecode-decoder-unittest.cc".as_ptr(),
                27,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/interpreter/bytecode-decoder-unittest.cc".as_ptr(),
                27,
            ),
            UniquePtrBytecodeDecoderTestDecodeBytecodeAndOperandsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BytecodeDecoderTestDecodeBytecodeAndOperandsTest>>(TestFactoryImplVtable::<BytecodeDecoderTestDecodeBytecodeAndOperandsTest>::new_bytecode_decoder_test_decode_bytecode_and_operands_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodesAndResult {
    pub bytecode: [u8; 32],
    pub length: usize,
    pub output: *const i8,
}

pub static TEST_BODY_CASES: rt::Const<[BytecodesAndResult; 18]> = rt::Const::new([
    BytecodesAndResult {
        bytecode: rt::filled([Bytecode::LdaSmi as u8, 1], 0u8),
        length: 2,
        output: c"            LdaSmi [1]".as_ptr(),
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
        output: c"      LdaSmi.Wide [1000]".as_ptr(),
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
        output: c"LdaSmi.ExtraWide [100000]".as_ptr(),
    },
    BytecodesAndResult {
        bytecode: rt::filled([Bytecode::LdaSmi as u8, 255], 0u8),
        length: 2,
        output: c"            LdaSmi [-1]".as_ptr(),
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
        output: c"      LdaSmi.Wide [-1000]".as_ptr(),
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
        output: c"LdaSmi.ExtraWide [-100000]".as_ptr(),
    },
    BytecodesAndResult {
        bytecode: rt::filled(
            [Bytecode::Star as u8, (UnoptimizedFrameConstants::REGISTER_FILE_FROM_FP / SYSTEM_POINTER_SIZE - 5) as u8],
            0u8,
        ),
        length: 2,
        output: c"            Star r5".as_ptr(),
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
        output: c"      Star.Wide r136".as_ptr(),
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
        output: c"CallAnyReceiver.Wide r134, r135-r144, FBV[177]".as_ptr(),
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
        output: c"         ForInPrepare r10-r12, FBV[11]".as_ptr(),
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
        output: c"   CallRuntime [IsSmi], r0-r0".as_ptr(),
    },
    BytecodesAndResult {
        bytecode: rt::filled([Bytecode::Ldar as u8, 4], 0u8),
        length: 2,
        output: c"            Ldar a1".as_ptr(),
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
        output: c"CreateObjectLiteral.Wide [513:0], FBV[1027], #a5".as_ptr(),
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
        output: c"JumpIfNull.ExtraWide [123456789]".as_ptr(),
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
        output: c"      CallJSRuntime [boolean_function], r0-r0".as_ptr(),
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
        output: c"         TestEqualStrict r0, EmbeddedFeedback[Boolean]".as_ptr(),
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
        output: c"         Add r0, EmbeddedFeedback[SignedSmall]".as_ptr(),
    },
    BytecodesAndResult {
        bytecode: rt::filled([Bytecode::Inc as u8, 1], 0u8),
        length: 2,
        output: c"            Inc EmbeddedFeedback[SignedSmall]".as_ptr(),
    },
]);

impl BytecodeDecoderTestDecodeBytecodeAndOperandsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const BYTECODE_DECODER_TEST_DECODE_BYTECODE_AND_OPERANDS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: BytecodeDecoderTestDecodeBytecodeAndOperandsTestVtable {
        destroy: BytecodeDecoderTestDecodeBytecodeAndOperandsTest::destroy,
        delete: |p0| unsafe {
            BytecodeDecoderTestDecodeBytecodeAndOperandsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BytecodeDecoderTestDecodeBytecodeAndOperandsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
