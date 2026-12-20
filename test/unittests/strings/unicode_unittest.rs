// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/strings/unicode-unittest.cc

use crate::imports::stderr;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{make_unique_T_712, unique_ptr_9a3e, unique_ptr_b701, unique_ptr_c9cf};
use crate::lib::__vector::vector::{vector_BigO, vector_JsType, vector_u16};
use crate::lib::initializer_list::initializer_list;
use crate::lib::string::basic_string;
use crate::src::base::logging::{
    CmpEQImpl_usize_usize, V8_Fatal, base_CmpEQImpl_T_T_424_88ed3, base_CmpEQImpl_T_i32_455_c5fa3,
};
use crate::src::base::vector::base_VectorOf_T_256_0bc23;
use crate::src::strings::unicode::{Utf16, Utf8};
use crate::src::strings::unicode_decoder::{DecoderTraits_Utf8Decoder, Utf8Decoder, Utf8DecoderBase};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetTestTypeId, MakeAndRegisterTestInfo};
use crate::third_party::utf8_decoder::utf8_decoder::Utf8DfaDecoder;

pub unsafe fn DecodeNormally(bytes: *const vector_JsType, output: *mut vector_BigO) {
    let mut cursor: usize = 0;
    while cursor < vector_JsType::size(bytes) {
        vector_BigO::__Cr_push_back_T_780bf(
            output,
            Utf8::ValueOf(vector_JsType::data_const(bytes).add(cursor), vector_JsType::size(bytes), &raw mut cursor),
        );
    }
}

pub unsafe fn DecodeUtf16(bytes: *const vector_JsType, output: *mut vector_BigO) {
    let utf8_data = base_VectorOf_T_256_0bc23::<u8>(bytes);
    rt::local!(decoder, Utf8Decoder);
    Utf8Decoder::ctor(decoder, utf8_data);
    rt::local!(utf16, vector_u16);
    vector_u16::__Cr_ctor_usize_1bd8b(utf16, (*decoder).base.utf16_length() as usize);
    let _utf16 = rt::guard(utf16);
    Utf8DecoderBase::<Utf8Decoder>::Decode_u16_ptr::<{ DecoderTraits_Utf8Decoder::kAllowIncompleteSequences }>(
        decoder as *mut Utf8DecoderBase<Utf8Decoder>,
        vector_u16::data(utf16),
        utf8_data,
    );
    // Decode back into code points
    let mut i: usize = 0;
    while i < vector_u16::size(utf16) {
        let b = *vector_u16::op_index(utf16, i);
        if Utf16::IsLeadSurrogate(b as i32) {
            i = i.wrapping_add(1);
            vector_BigO::__Cr_push_back_T_780bf(
                output,
                Utf16::CombineSurrogatePair(b as u32, *vector_u16::op_index(utf16, i) as u32) as u32,
            );
        } else {
            vector_BigO::__Cr_push_back_T_780bf(output, b as u32);
        }
        i = i.wrapping_add(1);
    }
}

pub unsafe fn DecodeIncrementally(bytes: *const vector_JsType, output: *mut vector_BigO) {
    let mut buffer: u32 = 0;
    let mut state = Utf8DfaDecoder::kAccept;
    let mut cursor = vector_JsType::data_const(bytes);
    let end = vector_JsType::data_const(bytes).add(vector_JsType::size(bytes));
    while cursor < end {
        let result = Utf8::ValueOfIncremental(&raw mut cursor, &raw mut state, &raw mut buffer);
        if result != Utf8::kIncomplete {
            vector_BigO::__Cr_push_back_T_7444b(output, result);
        }
    }
    let result = Utf8::ValueOfIncrementalFinish(&raw mut state);
    if result != Utf8::kBufferEmpty {
        vector_BigO::__Cr_push_back_T_7444b(output, result);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnicodeTest_Utf16BufferReuse_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnicodeTest_Utf16BufferReuse_Test_vtable {
    pub destroy: unsafe fn(*mut UnicodeTest_Utf16BufferReuse_Test),
    pub delete: unsafe fn(*mut UnicodeTest_Utf16BufferReuse_Test),
    pub SetUp: unsafe fn(*mut UnicodeTest_Utf16BufferReuse_Test),
    pub TearDown: unsafe fn(*mut UnicodeTest_Utf16BufferReuse_Test),
    pub TestBody: unsafe fn(*mut UnicodeTest_Utf16BufferReuse_Test),
    pub Setup: unsafe fn(*mut UnicodeTest_Utf16BufferReuse_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static UnicodeTest_Utf16BufferReuse_Test_VTABLE: rt::Const<
    (rt::VTable<UnicodeTest_Utf16BufferReuse_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnicodeTest_Utf16BufferReuse_Test_vtable {
        destroy: UnicodeTest_Utf16BufferReuse_Test::dtor,
        delete: |p0| unsafe {
            UnicodeTest_Utf16BufferReuse_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: UnicodeTest_Utf16BufferReuse_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl UnicodeTest_Utf16BufferReuse_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        // Not enough continuation bytes before string ends.
        rt::local!(data, [UnicodeTest_Utf16BufferReuse_Test_TestBody_TestCase; 7]);
        {
            let t_7: [u8; 1] = [0];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*(data as *mut UnicodeTest_Utf16BufferReuse_Test_TestBody_TestCase)).bytes,
                initializer_list::<u8> { __begin_: &raw const t_7 as *const u8, __size_: 1 },
            );
            let t_8: [u32; 1] = [0];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*(data as *mut UnicodeTest_Utf16BufferReuse_Test_TestBody_TestCase)).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_8 as *const u32, __size_: 1 },
            );
            let v_1 = (data as *mut UnicodeTest_Utf16BufferReuse_Test_TestBody_TestCase).add(1);
            let t_9: [u8; 2] = [0xC2, 0x80];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_1).bytes,
                initializer_list::<u8> { __begin_: &raw const t_9 as *const u8, __size_: 2 },
            );
            let t_10: [u32; 1] = [0x80];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_1).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_10 as *const u32, __size_: 1 },
            );
            let v_2 = (data as *mut UnicodeTest_Utf16BufferReuse_Test_TestBody_TestCase).add(2);
            let t_11: [u8; 3] = [0xE0, 0xA0, 0x80];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_2).bytes,
                initializer_list::<u8> { __begin_: &raw const t_11 as *const u8, __size_: 3 },
            );
            let t_12: [u32; 1] = [0x800];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_2).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_12 as *const u32, __size_: 1 },
            );
            let v_3 = (data as *mut UnicodeTest_Utf16BufferReuse_Test_TestBody_TestCase).add(3);
            let t_13: [u8; 4] = [0xF0, 0x90, 0x80, 0x80];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_3).bytes,
                initializer_list::<u8> { __begin_: &raw const t_13 as *const u8, __size_: 4 },
            );
            let t_14: [u32; 1] = [0x10000];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_3).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_14 as *const u32, __size_: 1 },
            );
            let v_4 = (data as *mut UnicodeTest_Utf16BufferReuse_Test_TestBody_TestCase).add(4);
            let t_15: [u8; 3] = [0xE0, 0xA0, 0x80];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_4).bytes,
                initializer_list::<u8> { __begin_: &raw const t_15 as *const u8, __size_: 3 },
            );
            let t_16: [u32; 1] = [0x800];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_4).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_16 as *const u32, __size_: 1 },
            );
            let v_5 = (data as *mut UnicodeTest_Utf16BufferReuse_Test_TestBody_TestCase).add(5);
            let t_17: [u8; 2] = [0xC2, 0x80];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_5).bytes,
                initializer_list::<u8> { __begin_: &raw const t_17 as *const u8, __size_: 2 },
            );
            let t_18: [u32; 1] = [0x80];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_5).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_18 as *const u32, __size_: 1 },
            );
            let v_6 = (data as *mut UnicodeTest_Utf16BufferReuse_Test_TestBody_TestCase).add(6);
            let t_19: [u8; 1] = [0];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_6).bytes,
                initializer_list::<u8> { __begin_: &raw const t_19 as *const u8, __size_: 1 },
            );
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_6).unicode_expected,
                initializer_list::<u32> { __begin_: &[0u32] as *const [u32; 1] as *const u32, __size_: 1 },
            );
        }
        let _data = rt::guard(data);
        for at_1 in rt::each_in(data) {
            rt::local!(test, UnicodeTest_Utf16BufferReuse_Test_TestBody_TestCase);
            UnicodeTest_Utf16BufferReuse_Test_TestBody_TestCase::ctor(test, at_1);
            let _test = rt::guard(test);
            // For figuring out which test fails:
            rt::fprintf(*stderr.p(), c"test: ".as_ptr(), rt::va!());
            for b in rt::values(
                vector_JsType::begin(&raw mut (*test).bytes).__i_,
                vector_JsType::end(&raw mut (*test).bytes).__i_,
            ) {
                rt::fprintf(*stderr.p(), c"%x ".as_ptr(), rt::va!(b as i32));
            }
            rt::fprintf(*stderr.p(), c"\n".as_ptr(), rt::va!());
            let mut output_utf16 = vector_BigO::new();
            let _output_utf16 = rt::guard(&raw mut output_utf16);
            DecodeUtf16(&raw const (*test).bytes, &raw mut output_utf16);
            let _cmp = CmpEQImpl_usize_usize(
                vector_BigO::size(&raw const output_utf16),
                vector_BigO::size(&raw const (*test).unicode_expected),
            );
            rt::check!(_cmp, V8_Fatal, c"output_utf16.size() == test.unicode_expected.size()");
            for i in 0..vector_BigO::size(&raw const output_utf16) {
                let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                    *vector_BigO::op_index(&raw mut output_utf16, i),
                    *vector_BigO::op_index(&raw mut (*test).unicode_expected, i),
                );
                rt::check!(_cmp, V8_Fatal, c"output_utf16[i] == test.unicode_expected[i]");
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const UnicodeTest_Utf16BufferReuse_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static UnicodeTest_Utf16BufferReuse_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_UnicodeTest_Utf16BufferReuse_Test_test_info_() {
    *UnicodeTest_Utf16BufferReuse_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9a3e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"UnicodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Utf16BufferReuse".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/strings/unicode-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    70,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/strings/unicode-unittest.cc".as_ptr(),
                70,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/strings/unicode-unittest.cc".as_ptr(),
                70,
            ),
            unique_ptr_9a3e::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<UnicodeTest_Utf16BufferReuse_Test>>(TestFactoryImpl::<
                    UnicodeTest_Utf16BufferReuse_Test,
                >::internal_new_38fda(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnicodeTest_Utf16BufferReuse_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

/// Not enough continuation bytes before string ends.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnicodeTest_Utf16BufferReuse_Test_TestBody_TestCase {
    pub bytes: vector_JsType,
    pub unicode_expected: vector_BigO,
}

impl rt::Destroy for UnicodeTest_Utf16BufferReuse_Test_TestBody_TestCase {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnicodeTest_Utf16BufferReuse_Test_TestBody_TestCase) {
        UnicodeTest_Utf16BufferReuse_Test_TestBody_TestCase::dtor(this)
    }
}

impl UnicodeTest_Utf16BufferReuse_Test_TestBody_TestCase {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        vector_JsType::__Cr_ctor_T_b7b0f(&raw mut (*this).bytes, &raw const (*p1).bytes);
        vector_BigO::__Cr_ctor_T_b7b0f(&raw mut (*this).unicode_expected, &raw const (*p1).unicode_expected);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_BigO::__Cr_dtor_6810b(&raw mut (*this).unicode_expected);
        vector_JsType::__Cr_dtor_6810b(&raw mut (*this).bytes);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnicodeTest_SurrogateOverrunsBuffer_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnicodeTest_SurrogateOverrunsBuffer_Test_vtable {
    pub destroy: unsafe fn(*mut UnicodeTest_SurrogateOverrunsBuffer_Test),
    pub delete: unsafe fn(*mut UnicodeTest_SurrogateOverrunsBuffer_Test),
    pub SetUp: unsafe fn(*mut UnicodeTest_SurrogateOverrunsBuffer_Test),
    pub TearDown: unsafe fn(*mut UnicodeTest_SurrogateOverrunsBuffer_Test),
    pub TestBody: unsafe fn(*mut UnicodeTest_SurrogateOverrunsBuffer_Test),
    pub Setup: unsafe fn(*mut UnicodeTest_SurrogateOverrunsBuffer_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static UnicodeTest_SurrogateOverrunsBuffer_Test_VTABLE: rt::Const<(
    rt::VTable<UnicodeTest_SurrogateOverrunsBuffer_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnicodeTest_SurrogateOverrunsBuffer_Test_vtable {
        destroy: UnicodeTest_SurrogateOverrunsBuffer_Test::dtor,
        delete: |p0| unsafe {
            UnicodeTest_SurrogateOverrunsBuffer_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: UnicodeTest_SurrogateOverrunsBuffer_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl UnicodeTest_SurrogateOverrunsBuffer_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut output_utf16 = vector_BigO::new();
        let _output_utf16 = rt::guard(&raw mut output_utf16);
        // Not enough continuation bytes before string ends.
        {
            let mut t_2 = rt::room!([u8; 6]);
            rt::temp!(t_1, vector_JsType);
            vector_JsType::__Cr_ctor_T_494ed(
                t_1.p(),
                initializer_list::<u8> {
                    __begin_: {
                        t_2 = [0, 0xF0, 0x90, 0x80, 0x80, 0];
                        &raw const t_2
                    } as *const u8,
                    __size_: 6,
                },
            );
            DecodeUtf16(t_1.live(), &raw mut output_utf16);
        }
        let _cmp = base_CmpEQImpl_T_i32_455_c5fa3(*vector_BigO::op_index(&raw mut output_utf16, 0), 0);
        rt::check!(_cmp, V8_Fatal, c"output_utf16[0] == 0x00");
        let _cmp = base_CmpEQImpl_T_i32_455_c5fa3(*vector_BigO::op_index(&raw mut output_utf16, 1), 0x10000);
        rt::check!(_cmp, V8_Fatal, c"output_utf16[1] == 0x10000");
        let _cmp = base_CmpEQImpl_T_i32_455_c5fa3(*vector_BigO::op_index(&raw mut output_utf16, 0), 0);
        rt::check!(_cmp, V8_Fatal, c"output_utf16[0] == 0x00");
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const UnicodeTest_SurrogateOverrunsBuffer_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static UnicodeTest_SurrogateOverrunsBuffer_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_UnicodeTest_SurrogateOverrunsBuffer_Test_test_info_() {
    *UnicodeTest_SurrogateOverrunsBuffer_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_c9cf);
            <basic_string<i8>>::ctor_0(t_1.p(), c"UnicodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"SurrogateOverrunsBuffer".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/strings/unicode-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        104,
                    );
                    t_2.live()
                },
                GetTestTypeId(),
                SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/strings/unicode-unittest.cc".as_ptr(),
                    104,
                ),
                SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/strings/unicode-unittest.cc".as_ptr(),
                    104,
                ),
                unique_ptr_c9cf::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<UnicodeTest_SurrogateOverrunsBuffer_Test>>(
                        TestFactoryImpl::<UnicodeTest_SurrogateOverrunsBuffer_Test>::internal_new_88815(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl UnicodeTest_SurrogateOverrunsBuffer_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_vtable {
    pub destroy: unsafe fn(*mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test),
    pub delete: unsafe fn(*mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test),
    pub SetUp: unsafe fn(*mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test),
    pub TearDown: unsafe fn(*mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test),
    pub TestBody: unsafe fn(*mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test),
    pub Setup: unsafe fn(
        *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_VTABLE: rt::Const<(
    rt::VTable<UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_vtable {
        destroy: UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test::dtor,
        delete: |p0| unsafe {
            UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        // Unfortunately, V8 has two UTF-8 decoders. This test checks that they
        // produce the same result. This test was inspired by
        // https://www.cl.cam.ac.uk/~mgk25/ucs/examples/UTF-8-test.txt .
        // Correct UTF-8 text.
        // First possible sequence of a certain length:
        // 1 byte
        // 2 bytes
        // 3 bytes
        // 4 bytes
        // 5 bytes (not supported)
        // 6 bytes (not supported)
        // Last possible sequence of certain length:
        // 1 byte
        // 2 bytes
        // 3 bytes
        // 4 bytes (this sequence is not a valid code point)
        // 5 bytes (not supported)
        // 6 bytes (not supported)
        // Other boundary conditions:
        // U+fffd (invalid code point)
        // U+10ffff (last valid code point)
        // First invalid (too large) code point
        // Malformed sequences:
        // Unexpected continuation bytes:
        // First continuation byte
        // Last continuation byte
        // 2 continuation bytes
        // 3 continuation bytes
        // 4 continuation bytes
        // 5 continuation bytes
        // 6 continuation bytes
        // 7 continuation bytes
        // Sequence of all 64 possible continuation bytes
        // Using each possible continuation byte in a two-byte sequence:
        // Lonely first bytes:
        // All 32 first bytes of 32-byte sequences, each followed by a space
        // (generates 32 invalid char + space sequences.
        // All 16 first bytes of 3-byte sequences, each followed by a space
        // (generates 16 invalid char + space sequences):
        // All 8 first bytes of 4-byte sequences, each followed by a space
        // (generates 8 invalid char + space sequences):
        // All 4 first bytes of 5-byte sequences (not supported), each followed by
        // a space (generates 4 invalid char + space sequences):
        // All 2 first bytes of 6-byte sequences (not supported), each followed by
        // a space (generates 2 invalid char + space sequences):
        // Sequences with last continuation byte missing. Normally the whole
        // incomplete sequence generates a single invalid character (exceptions
        // explained below).
        // 2-byte sequences with last byte missing
        // 3-byte sequences with last byte missing.
        // Start of an overlong sequence. The first "maximal subpart" is the first
        // byte; it creates an invalid character. Each following byte generates an
        // invalid character too.
        // 4-byte sequences with last byte missing
        // Start of an overlong sequence. The first "maximal subpart" is the first
        // byte; it creates an invalid character. Each following byte generates an
        // invalid character too.
        // 5-byte sequences (not supported) with last byte missing
        // 6-byte sequences (not supported) with last byte missing
        // Concatenation of incomplete sequences: above incomplete sequences
        // concatenated.
        // Incomplete sequence tests repeated with a space after the incomplete
        // sequence.
        // 2-byte sequences with last byte missing
        // 3-byte sequences with last byte missing
        // Start of overlong 3-byte sequence with last byte missing
        // 4-byte sequences with last byte missing
        // Start of overlong 4-byte sequence with last byte missing
        // 5-byte sequences (not supported) with last byte missing
        // 6-byte sequences (not supported) with last byte missing
        // Impossible bytes
        // Lead-byte-like bytes which aren't valid lead bytes.
        // Overlong sequences:
        // Overlong encodings for "/"
        // 5-byte sequence (not supported anyway)
        // 6-byte sequence (not supported anyway)
        // Maximum overlong sequences
        // 5-byte sequence (not supported anyway)
        // 6-byte sequence (not supported anyway)
        // Overlong encodings for 0
        // 5-byte sequence (not supported anyway)
        // 6-byte sequence (not supported anyway)
        // Illegal code positions:
        // Single UTF-16 surrogates
        // Paired surrogates
        // Surrogates with the last byte missing.
        // Other non-characters
        rt::local!(data, [UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase; 132]);
        {
            let t_132: [u8; 11] = [0xCE, 0xBA, 0xE1, 0xBD, 0xB9, 0xCF, 0x83, 0xCE, 0xBC, 0xCE, 0xB5];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*(data
                    as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase))
                    .bytes,
                initializer_list::<u8> { __begin_: &raw const t_132 as *const u8, __size_: 11 },
            );
            let t_133: [u32; 5] = [0x3BA, 0x1F79, 0x3C3, 0x3BC, 0x3B5];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*(data
                    as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase))
                    .unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_133 as *const u32, __size_: 5 },
            );
            let v_1 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(1);
            let t_134: [u8; 1] = [0];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_1).bytes,
                initializer_list::<u8> { __begin_: &raw const t_134 as *const u8, __size_: 1 },
            );
            let t_135: [u32; 1] = [0];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_1).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_135 as *const u32, __size_: 1 },
            );
            let v_2 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(2);
            let t_136: [u8; 2] = [0xC2, 0x80];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_2).bytes,
                initializer_list::<u8> { __begin_: &raw const t_136 as *const u8, __size_: 2 },
            );
            let t_137: [u32; 1] = [0x80];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_2).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_137 as *const u32, __size_: 1 },
            );
            let v_3 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(3);
            let t_138: [u8; 3] = [0xE0, 0xA0, 0x80];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_3).bytes,
                initializer_list::<u8> { __begin_: &raw const t_138 as *const u8, __size_: 3 },
            );
            let t_139: [u32; 1] = [0x800];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_3).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_139 as *const u32, __size_: 1 },
            );
            let v_4 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(4);
            let t_140: [u8; 4] = [0xF0, 0x90, 0x80, 0x80];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_4).bytes,
                initializer_list::<u8> { __begin_: &raw const t_140 as *const u8, __size_: 4 },
            );
            let t_141: [u32; 1] = [0x10000];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_4).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_141 as *const u32, __size_: 1 },
            );
            let v_5 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(5);
            let t_142: [u8; 5] = [0xF8, 0x88, 0x80, 0x80, 0x80];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_5).bytes,
                initializer_list::<u8> { __begin_: &raw const t_142 as *const u8, __size_: 5 },
            );
            let t_143: [u32; 5] = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_5).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_143 as *const u32, __size_: 5 },
            );
            let v_6 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(6);
            let t_144: [u8; 6] = [0xFC, 0x84, 0x80, 0x80, 0x80, 0x80];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_6).bytes,
                initializer_list::<u8> { __begin_: &raw const t_144 as *const u8, __size_: 6 },
            );
            let t_145: [u32; 6] = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_6).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_145 as *const u32, __size_: 6 },
            );
            let v_7 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(7);
            let t_146: [u8; 1] = [0x7F];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_7).bytes,
                initializer_list::<u8> { __begin_: &raw const t_146 as *const u8, __size_: 1 },
            );
            let t_147: [u32; 1] = [0x7F];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_7).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_147 as *const u32, __size_: 1 },
            );
            let v_8 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(8);
            let t_148: [u8; 2] = [0xDF, 0xBF];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_8).bytes,
                initializer_list::<u8> { __begin_: &raw const t_148 as *const u8, __size_: 2 },
            );
            let t_149: [u32; 1] = [0x7FF];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_8).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_149 as *const u32, __size_: 1 },
            );
            let v_9 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(9);
            let t_150: [u8; 3] = [0xEF, 0xBF, 0xBF];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_9).bytes,
                initializer_list::<u8> { __begin_: &raw const t_150 as *const u8, __size_: 3 },
            );
            let t_151: [u32; 1] = [0xFFFF];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_9).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_151 as *const u32, __size_: 1 },
            );
            let v_10 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(10);
            let t_152: [u8; 4] = [0xF7, 0xBF, 0xBF, 0xBF];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_10).bytes,
                initializer_list::<u8> { __begin_: &raw const t_152 as *const u8, __size_: 4 },
            );
            let t_153: [u32; 4] = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_10).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_153 as *const u32, __size_: 4 },
            );
            let v_11 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(11);
            let t_154: [u8; 5] = [0xFB, 0xBF, 0xBF, 0xBF, 0xBF];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_11).bytes,
                initializer_list::<u8> { __begin_: &raw const t_154 as *const u8, __size_: 5 },
            );
            let t_155: [u32; 5] = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_11).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_155 as *const u32, __size_: 5 },
            );
            let v_12 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(12);
            let t_156: [u8; 6] = [0xFD, 0xBF, 0xBF, 0xBF, 0xBF, 0xBF];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_12).bytes,
                initializer_list::<u8> { __begin_: &raw const t_156 as *const u8, __size_: 6 },
            );
            let t_157: [u32; 6] = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_12).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_157 as *const u32, __size_: 6 },
            );
            let v_13 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(13);
            let t_158: [u8; 3] = [0xED, 0x9F, 0xBF];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_13).bytes,
                initializer_list::<u8> { __begin_: &raw const t_158 as *const u8, __size_: 3 },
            );
            let t_159: [u32; 1] = [0xD7FF];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_13).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_159 as *const u32, __size_: 1 },
            );
            let v_14 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(14);
            let t_160: [u8; 3] = [0xEE, 0x80, 0x80];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_14).bytes,
                initializer_list::<u8> { __begin_: &raw const t_160 as *const u8, __size_: 3 },
            );
            let t_161: [u32; 1] = [0xE000];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_14).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_161 as *const u32, __size_: 1 },
            );
            let v_15 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(15);
            let t_162: [u8; 3] = [0xEF, 0xBF, 0xBD];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_15).bytes,
                initializer_list::<u8> { __begin_: &raw const t_162 as *const u8, __size_: 3 },
            );
            let t_163: [u32; 1] = [0xFFFD];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_15).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_163 as *const u32, __size_: 1 },
            );
            let v_16 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(16);
            let t_164: [u8; 4] = [0xF4, 0x8F, 0xBF, 0xBF];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_16).bytes,
                initializer_list::<u8> { __begin_: &raw const t_164 as *const u8, __size_: 4 },
            );
            let t_165: [u32; 1] = [0x10FFFF];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_16).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_165 as *const u32, __size_: 1 },
            );
            let v_17 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(17);
            let t_166: [u8; 4] = [0xF4, 0x90, 0x80, 0x80];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_17).bytes,
                initializer_list::<u8> { __begin_: &raw const t_166 as *const u8, __size_: 4 },
            );
            let t_167: [u32; 4] = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_17).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_167 as *const u32, __size_: 4 },
            );
            let v_18 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(18);
            let t_168: [u8; 1] = [0x80];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_18).bytes,
                initializer_list::<u8> { __begin_: &raw const t_168 as *const u8, __size_: 1 },
            );
            let t_169: [u32; 1] = [0xFFFD];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_18).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_169 as *const u32, __size_: 1 },
            );
            let v_19 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(19);
            let t_170: [u8; 1] = [0xBF];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_19).bytes,
                initializer_list::<u8> { __begin_: &raw const t_170 as *const u8, __size_: 1 },
            );
            let t_171: [u32; 1] = [0xFFFD];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_19).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_171 as *const u32, __size_: 1 },
            );
            let v_20 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(20);
            let t_172: [u8; 2] = [0x80, 0xBF];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_20).bytes,
                initializer_list::<u8> { __begin_: &raw const t_172 as *const u8, __size_: 2 },
            );
            let t_173: [u32; 2] = [0xFFFD, 0xFFFD];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_20).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_173 as *const u32, __size_: 2 },
            );
            let v_21 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(21);
            let t_174: [u8; 3] = [0x80, 0xBF, 0x80];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_21).bytes,
                initializer_list::<u8> { __begin_: &raw const t_174 as *const u8, __size_: 3 },
            );
            let t_175: [u32; 3] = [0xFFFD, 0xFFFD, 0xFFFD];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_21).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_175 as *const u32, __size_: 3 },
            );
            let v_22 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(22);
            let t_176: [u8; 4] = [0x80, 0xBF, 0x80, 0xBF];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_22).bytes,
                initializer_list::<u8> { __begin_: &raw const t_176 as *const u8, __size_: 4 },
            );
            let t_177: [u32; 4] = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_22).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_177 as *const u32, __size_: 4 },
            );
            let v_23 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(23);
            let t_178: [u8; 5] = [0x80, 0xBF, 0x80, 0xBF, 0x80];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_23).bytes,
                initializer_list::<u8> { __begin_: &raw const t_178 as *const u8, __size_: 5 },
            );
            let t_179: [u32; 5] = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_23).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_179 as *const u32, __size_: 5 },
            );
            let v_24 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(24);
            let t_180: [u8; 6] = [0x80, 0xBF, 0x80, 0xBF, 0x80, 0xBF];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_24).bytes,
                initializer_list::<u8> { __begin_: &raw const t_180 as *const u8, __size_: 6 },
            );
            let t_181: [u32; 6] = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_24).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_181 as *const u32, __size_: 6 },
            );
            let v_25 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(25);
            let t_182: [u8; 7] = [0x80, 0xBF, 0x80, 0xBF, 0x80, 0xBF, 0xBF];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_25).bytes,
                initializer_list::<u8> { __begin_: &raw const t_182 as *const u8, __size_: 7 },
            );
            let t_183: [u32; 7] = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_25).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_183 as *const u32, __size_: 7 },
            );
            let v_26 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(26);
            let t_184: [u8; 64] = [
                0x80, 0x81, 0x82, 0x83, 0x84, 0x85, 0x86, 0x87, 0x88, 0x89, 0x8A, 0x8B, 0x8C, 0x8D, 0x8E, 0x8F, 0x90,
                0x91, 0x92, 0x93, 0x94, 0x95, 0x96, 0x97, 0x98, 0x99, 0x9A, 0x9B, 0x9C, 0x9D, 0x9E, 0x9F, 0xA0, 0xA1,
                0xA2, 0xA3, 0xA4, 0xA5, 0xA6, 0xA7, 0xA8, 0xA9, 0xAA, 0xAB, 0xAC, 0xAD, 0xAE, 0xAF, 0xB0, 0xB1, 0xB2,
                0xB3, 0xB4, 0xB5, 0xB6, 0xB7, 0xB8, 0xB9, 0xBA, 0xBB, 0xBC, 0xBD, 0xBE, 0xBF,
            ];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_26).bytes,
                initializer_list::<u8> { __begin_: &raw const t_184 as *const u8, __size_: 64 },
            );
            let t_185: [u32; 64] = [
                0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD,
                0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD,
                0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD,
                0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD,
                0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD,
            ];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_26).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_185 as *const u32, __size_: 64 },
            );
            let v_27 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(27);
            let t_186: [u8; 128] = [
                0xD0, 0x80, 0xD0, 0x81, 0xD0, 0x82, 0xD0, 0x83, 0xD0, 0x84, 0xD0, 0x85, 0xD0, 0x86, 0xD0, 0x87, 0xD0,
                0x88, 0xD0, 0x89, 0xD0, 0x8A, 0xD0, 0x8B, 0xD0, 0x8C, 0xD0, 0x8D, 0xD0, 0x8E, 0xD0, 0x8F, 0xD0, 0x90,
                0xD0, 0x91, 0xD0, 0x92, 0xD0, 0x93, 0xD0, 0x94, 0xD0, 0x95, 0xD0, 0x96, 0xD0, 0x97, 0xD0, 0x98, 0xD0,
                0x99, 0xD0, 0x9A, 0xD0, 0x9B, 0xD0, 0x9C, 0xD0, 0x9D, 0xD0, 0x9E, 0xD0, 0x9F, 0xD0, 0xA0, 0xD0, 0xA1,
                0xD0, 0xA2, 0xD0, 0xA3, 0xD0, 0xA4, 0xD0, 0xA5, 0xD0, 0xA6, 0xD0, 0xA7, 0xD0, 0xA8, 0xD0, 0xA9, 0xD0,
                0xAA, 0xD0, 0xAB, 0xD0, 0xAC, 0xD0, 0xAD, 0xD0, 0xAE, 0xD0, 0xAF, 0xD0, 0xB0, 0xD0, 0xB1, 0xD0, 0xB2,
                0xD0, 0xB3, 0xD0, 0xB4, 0xD0, 0xB5, 0xD0, 0xB6, 0xD0, 0xB7, 0xD0, 0xB8, 0xD0, 0xB9, 0xD0, 0xBA, 0xD0,
                0xBB, 0xD0, 0xBC, 0xD0, 0xBD, 0xD0, 0xBE, 0xD0, 0xBF,
            ];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_27).bytes,
                initializer_list::<u8> { __begin_: &raw const t_186 as *const u8, __size_: 128 },
            );
            let t_187: [u32; 64] = [
                0x400, 0x401, 0x402, 0x403, 0x404, 0x405, 0x406, 0x407, 0x408, 0x409, 0x40A, 0x40B, 0x40C, 0x40D,
                0x40E, 0x40F, 0x410, 0x411, 0x412, 0x413, 0x414, 0x415, 0x416, 0x417, 0x418, 0x419, 0x41A, 0x41B,
                0x41C, 0x41D, 0x41E, 0x41F, 0x420, 0x421, 0x422, 0x423, 0x424, 0x425, 0x426, 0x427, 0x428, 0x429,
                0x42A, 0x42B, 0x42C, 0x42D, 0x42E, 0x42F, 0x430, 0x431, 0x432, 0x433, 0x434, 0x435, 0x436, 0x437,
                0x438, 0x439, 0x43A, 0x43B, 0x43C, 0x43D, 0x43E, 0x43F,
            ];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_27).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_187 as *const u32, __size_: 64 },
            );
            let v_28 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(28);
            let t_188: [u8; 64] = [
                0xC0, 0x20, 0xC1, 0x20, 0xC2, 0x20, 0xC3, 0x20, 0xC4, 0x20, 0xC5, 0x20, 0xC6, 0x20, 0xC7, 0x20, 0xC8,
                0x20, 0xC9, 0x20, 0xCA, 0x20, 0xCB, 0x20, 0xCC, 0x20, 0xCD, 0x20, 0xCE, 0x20, 0xCF, 0x20, 0xD0, 0x20,
                0xD1, 0x20, 0xD2, 0x20, 0xD3, 0x20, 0xD4, 0x20, 0xD5, 0x20, 0xD6, 0x20, 0xD7, 0x20, 0xD8, 0x20, 0xD9,
                0x20, 0xDA, 0x20, 0xDB, 0x20, 0xDC, 0x20, 0xDD, 0x20, 0xDE, 0x20, 0xDF, 0x20,
            ];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_28).bytes,
                initializer_list::<u8> { __begin_: &raw const t_188 as *const u8, __size_: 64 },
            );
            let t_189: [u32; 64] = [
                0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20,
                0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20,
                0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20,
                0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20,
                0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20,
            ];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_28).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_189 as *const u32, __size_: 64 },
            );
            let v_29 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(29);
            let t_190: [u8; 32] = [
                0xE0, 0x20, 0xE1, 0x20, 0xE2, 0x20, 0xE3, 0x20, 0xE4, 0x20, 0xE5, 0x20, 0xE6, 0x20, 0xE7, 0x20, 0xE8,
                0x20, 0xE9, 0x20, 0xEA, 0x20, 0xEB, 0x20, 0xEC, 0x20, 0xED, 0x20, 0xEE, 0x20, 0xEF, 0x20,
            ];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_29).bytes,
                initializer_list::<u8> { __begin_: &raw const t_190 as *const u8, __size_: 32 },
            );
            let t_191: [u32; 32] = [
                0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20,
                0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20,
                0xFFFD, 0x20, 0xFFFD, 0x20,
            ];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_29).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_191 as *const u32, __size_: 32 },
            );
            let v_30 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(30);
            let t_192: [u8; 16] =
                [0xF0, 0x20, 0xF1, 0x20, 0xF2, 0x20, 0xF3, 0x20, 0xF4, 0x20, 0xF5, 0x20, 0xF6, 0x20, 0xF7, 0x20];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_30).bytes,
                initializer_list::<u8> { __begin_: &raw const t_192 as *const u8, __size_: 16 },
            );
            let t_193: [u32; 16] = [
                0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20,
                0xFFFD, 0x20,
            ];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_30).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_193 as *const u32, __size_: 16 },
            );
            let v_31 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(31);
            let t_194: [u8; 8] = [0xF8, 0x20, 0xF9, 0x20, 0xFA, 0x20, 0xFB, 0x20];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_31).bytes,
                initializer_list::<u8> { __begin_: &raw const t_194 as *const u8, __size_: 8 },
            );
            let t_195: [u32; 8] = [0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_31).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_195 as *const u32, __size_: 8 },
            );
            let v_32 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(32);
            let t_196: [u8; 4] = [0xFC, 0x20, 0xFD, 0x20];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_32).bytes,
                initializer_list::<u8> { __begin_: &raw const t_196 as *const u8, __size_: 4 },
            );
            let t_197: [u32; 4] = [0xFFFD, 0x20, 0xFFFD, 0x20];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_32).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_197 as *const u32, __size_: 4 },
            );
            let v_33 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(33);
            let t_198: [u8; 1] = [0xC0];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_33).bytes,
                initializer_list::<u8> { __begin_: &raw const t_198 as *const u8, __size_: 1 },
            );
            let t_199: [u32; 1] = [0xFFFD];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_33).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_199 as *const u32, __size_: 1 },
            );
            let v_34 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(34);
            let t_200: [u8; 1] = [0xDF];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_34).bytes,
                initializer_list::<u8> { __begin_: &raw const t_200 as *const u8, __size_: 1 },
            );
            let t_201: [u32; 1] = [0xFFFD];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_34).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_201 as *const u32, __size_: 1 },
            );
            let v_35 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(35);
            let t_202: [u8; 2] = [0xE8, 0x80];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_35).bytes,
                initializer_list::<u8> { __begin_: &raw const t_202 as *const u8, __size_: 2 },
            );
            let t_203: [u32; 1] = [0xFFFD];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_35).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_203 as *const u32, __size_: 1 },
            );
            let v_36 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(36);
            let t_204: [u8; 2] = [0xE0, 0xBF];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_36).bytes,
                initializer_list::<u8> { __begin_: &raw const t_204 as *const u8, __size_: 2 },
            );
            let t_205: [u32; 1] = [0xFFFD];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_36).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_205 as *const u32, __size_: 1 },
            );
            let v_37 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(37);
            let t_206: [u8; 2] = [0xEF, 0xBF];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_37).bytes,
                initializer_list::<u8> { __begin_: &raw const t_206 as *const u8, __size_: 2 },
            );
            let t_207: [u32; 1] = [0xFFFD];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_37).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_207 as *const u32, __size_: 1 },
            );
            let v_38 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(38);
            let t_208: [u8; 2] = [0xE0, 0x80];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_38).bytes,
                initializer_list::<u8> { __begin_: &raw const t_208 as *const u8, __size_: 2 },
            );
            let t_209: [u32; 2] = [0xFFFD, 0xFFFD];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_38).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_209 as *const u32, __size_: 2 },
            );
            let v_39 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(39);
            let t_210: [u8; 3] = [0xF1, 0x80, 0x80];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_39).bytes,
                initializer_list::<u8> { __begin_: &raw const t_210 as *const u8, __size_: 3 },
            );
            let t_211: [u32; 1] = [0xFFFD];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_39).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_211 as *const u32, __size_: 1 },
            );
            let v_40 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(40);
            let t_212: [u8; 3] = [0xF4, 0x8F, 0xBF];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_40).bytes,
                initializer_list::<u8> { __begin_: &raw const t_212 as *const u8, __size_: 3 },
            );
            let t_213: [u32; 1] = [0xFFFD];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_40).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_213 as *const u32, __size_: 1 },
            );
            let v_41 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(41);
            let t_214: [u8; 3] = [0xF0, 0x80, 0x80];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_41).bytes,
                initializer_list::<u8> { __begin_: &raw const t_214 as *const u8, __size_: 3 },
            );
            let t_215: [u32; 3] = [0xFFFD, 0xFFFD, 0xFFFD];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_41).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_215 as *const u32, __size_: 3 },
            );
            let v_42 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(42);
            let t_216: [u8; 4] = [0xF8, 0x80, 0x80, 0x80];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_42).bytes,
                initializer_list::<u8> { __begin_: &raw const t_216 as *const u8, __size_: 4 },
            );
            let t_217: [u32; 4] = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_42).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_217 as *const u32, __size_: 4 },
            );
            let v_43 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(43);
            let t_218: [u8; 4] = [0xFB, 0xBF, 0xBF, 0xBF];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_43).bytes,
                initializer_list::<u8> { __begin_: &raw const t_218 as *const u8, __size_: 4 },
            );
            let t_219: [u32; 4] = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_43).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_219 as *const u32, __size_: 4 },
            );
            let v_44 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(44);
            let t_220: [u8; 5] = [0xFC, 0x80, 0x80, 0x80, 0x80];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_44).bytes,
                initializer_list::<u8> { __begin_: &raw const t_220 as *const u8, __size_: 5 },
            );
            let t_221: [u32; 5] = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_44).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_221 as *const u32, __size_: 5 },
            );
            let v_45 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(45);
            let t_222: [u8; 5] = [0xFD, 0xBF, 0xBF, 0xBF, 0xBF];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_45).bytes,
                initializer_list::<u8> { __begin_: &raw const t_222 as *const u8, __size_: 5 },
            );
            let t_223: [u32; 5] = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_45).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_223 as *const u32, __size_: 5 },
            );
            let v_46 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(46);
            let t_224: [u8; 37] = [
                0xC0, 0xDF, 0xE8, 0x80, 0xE0, 0xBF, 0xEF, 0xBF, 0xE0, 0x80, 0xF1, 0x80, 0x80, 0xF4, 0x8F, 0xBF, 0xF0,
                0x80, 0x80, 0xF8, 0x80, 0x80, 0x80, 0xFB, 0xBF, 0xBF, 0xBF, 0xFC, 0x80, 0x80, 0x80, 0x80, 0xFD, 0xBF,
                0xBF, 0xBF, 0xBF,
            ];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_46).bytes,
                initializer_list::<u8> { __begin_: &raw const t_224 as *const u8, __size_: 37 },
            );
            let t_225: [u32; 30] = [
                0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD,
                0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD,
                0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD,
            ];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_46).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_225 as *const u32, __size_: 30 },
            );
            let v_47 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(47);
            let t_226: [u8; 2] = [0xC0, 0x20];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_47).bytes,
                initializer_list::<u8> { __begin_: &raw const t_226 as *const u8, __size_: 2 },
            );
            let t_227: [u32; 2] = [0xFFFD, 0x20];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_47).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_227 as *const u32, __size_: 2 },
            );
            let v_48 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(48);
            let t_228: [u8; 2] = [0xDF, 0x20];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_48).bytes,
                initializer_list::<u8> { __begin_: &raw const t_228 as *const u8, __size_: 2 },
            );
            let t_229: [u32; 2] = [0xFFFD, 0x20];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_48).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_229 as *const u32, __size_: 2 },
            );
            let v_49 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(49);
            let t_230: [u8; 3] = [0xE8, 0x80, 0x20];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_49).bytes,
                initializer_list::<u8> { __begin_: &raw const t_230 as *const u8, __size_: 3 },
            );
            let t_231: [u32; 2] = [0xFFFD, 0x20];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_49).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_231 as *const u32, __size_: 2 },
            );
            let v_50 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(50);
            let t_232: [u8; 3] = [0xE0, 0xBF, 0x20];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_50).bytes,
                initializer_list::<u8> { __begin_: &raw const t_232 as *const u8, __size_: 3 },
            );
            let t_233: [u32; 2] = [0xFFFD, 0x20];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_50).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_233 as *const u32, __size_: 2 },
            );
            let v_51 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(51);
            let t_234: [u8; 3] = [0xEF, 0xBF, 0x20];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_51).bytes,
                initializer_list::<u8> { __begin_: &raw const t_234 as *const u8, __size_: 3 },
            );
            let t_235: [u32; 2] = [0xFFFD, 0x20];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_51).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_235 as *const u32, __size_: 2 },
            );
            let v_52 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(52);
            let t_236: [u8; 3] = [0xE0, 0x80, 0x20];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_52).bytes,
                initializer_list::<u8> { __begin_: &raw const t_236 as *const u8, __size_: 3 },
            );
            let t_237: [u32; 3] = [0xFFFD, 0xFFFD, 0x20];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_52).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_237 as *const u32, __size_: 3 },
            );
            let v_53 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(53);
            let t_238: [u8; 4] = [0xF1, 0x80, 0x80, 0x20];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_53).bytes,
                initializer_list::<u8> { __begin_: &raw const t_238 as *const u8, __size_: 4 },
            );
            let t_239: [u32; 2] = [0xFFFD, 0x20];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_53).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_239 as *const u32, __size_: 2 },
            );
            let v_54 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(54);
            let t_240: [u8; 4] = [0xF4, 0x8F, 0xBF, 0x20];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_54).bytes,
                initializer_list::<u8> { __begin_: &raw const t_240 as *const u8, __size_: 4 },
            );
            let t_241: [u32; 2] = [0xFFFD, 0x20];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_54).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_241 as *const u32, __size_: 2 },
            );
            let v_55 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(55);
            let t_242: [u8; 4] = [0xF0, 0x80, 0x80, 0x20];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_55).bytes,
                initializer_list::<u8> { __begin_: &raw const t_242 as *const u8, __size_: 4 },
            );
            let t_243: [u32; 4] = [0xFFFD, 0xFFFD, 0xFFFD, 0x20];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_55).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_243 as *const u32, __size_: 4 },
            );
            let v_56 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(56);
            let t_244: [u8; 5] = [0xF8, 0x80, 0x80, 0x80, 0x20];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_56).bytes,
                initializer_list::<u8> { __begin_: &raw const t_244 as *const u8, __size_: 5 },
            );
            let t_245: [u32; 5] = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0x20];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_56).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_245 as *const u32, __size_: 5 },
            );
            let v_57 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(57);
            let t_246: [u8; 5] = [0xFB, 0xBF, 0xBF, 0xBF, 0x20];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_57).bytes,
                initializer_list::<u8> { __begin_: &raw const t_246 as *const u8, __size_: 5 },
            );
            let t_247: [u32; 5] = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0x20];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_57).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_247 as *const u32, __size_: 5 },
            );
            let v_58 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(58);
            let t_248: [u8; 6] = [0xFC, 0x80, 0x80, 0x80, 0x80, 0x20];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_58).bytes,
                initializer_list::<u8> { __begin_: &raw const t_248 as *const u8, __size_: 6 },
            );
            let t_249: [u32; 6] = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0x20];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_58).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_249 as *const u32, __size_: 6 },
            );
            let v_59 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(59);
            let t_250: [u8; 6] = [0xFD, 0xBF, 0xBF, 0xBF, 0xBF, 0x20];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_59).bytes,
                initializer_list::<u8> { __begin_: &raw const t_250 as *const u8, __size_: 6 },
            );
            let t_251: [u32; 6] = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0x20];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_59).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_251 as *const u32, __size_: 6 },
            );
            let v_60 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(60);
            let t_252: [u8; 1] = [0xFE];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_60).bytes,
                initializer_list::<u8> { __begin_: &raw const t_252 as *const u8, __size_: 1 },
            );
            let t_253: [u32; 1] = [0xFFFD];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_60).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_253 as *const u32, __size_: 1 },
            );
            let v_61 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(61);
            let t_254: [u8; 1] = [0xFF];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_61).bytes,
                initializer_list::<u8> { __begin_: &raw const t_254 as *const u8, __size_: 1 },
            );
            let t_255: [u32; 1] = [0xFFFD];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_61).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_255 as *const u32, __size_: 1 },
            );
            let v_62 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(62);
            let t_256: [u8; 4] = [0xFE, 0xFE, 0xFF, 0xFF];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_62).bytes,
                initializer_list::<u8> { __begin_: &raw const t_256 as *const u8, __size_: 4 },
            );
            let t_257: [u32; 4] = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_62).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_257 as *const u32, __size_: 4 },
            );
            let v_63 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(63);
            let t_258: [u8; 1] = [0xC0];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_63).bytes,
                initializer_list::<u8> { __begin_: &raw const t_258 as *const u8, __size_: 1 },
            );
            let t_259: [u32; 1] = [0xFFFD];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_63).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_259 as *const u32, __size_: 1 },
            );
            let v_64 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(64);
            let t_260: [u8; 2] = [0xC0, 0xAA];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_64).bytes,
                initializer_list::<u8> { __begin_: &raw const t_260 as *const u8, __size_: 2 },
            );
            let t_261: [u32; 2] = [0xFFFD, 0xFFFD];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_64).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_261 as *const u32, __size_: 2 },
            );
            let v_65 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(65);
            let t_262: [u8; 1] = [0xC1];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_65).bytes,
                initializer_list::<u8> { __begin_: &raw const t_262 as *const u8, __size_: 1 },
            );
            let t_263: [u32; 1] = [0xFFFD];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_65).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_263 as *const u32, __size_: 1 },
            );
            let v_66 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(66);
            let t_264: [u8; 2] = [0xC1, 0xAA];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_66).bytes,
                initializer_list::<u8> { __begin_: &raw const t_264 as *const u8, __size_: 2 },
            );
            let t_265: [u32; 2] = [0xFFFD, 0xFFFD];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_66).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_265 as *const u32, __size_: 2 },
            );
            let v_67 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(67);
            let t_266: [u8; 1] = [0xF5];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_67).bytes,
                initializer_list::<u8> { __begin_: &raw const t_266 as *const u8, __size_: 1 },
            );
            let t_267: [u32; 1] = [0xFFFD];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_67).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_267 as *const u32, __size_: 1 },
            );
            let v_68 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(68);
            let t_268: [u8; 4] = [0xF5, 0xAA, 0xAA, 0xAA];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_68).bytes,
                initializer_list::<u8> { __begin_: &raw const t_268 as *const u8, __size_: 4 },
            );
            let t_269: [u32; 4] = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_68).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_269 as *const u32, __size_: 4 },
            );
            let v_69 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(69);
            let t_270: [u8; 1] = [0xF6];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_69).bytes,
                initializer_list::<u8> { __begin_: &raw const t_270 as *const u8, __size_: 1 },
            );
            let t_271: [u32; 1] = [0xFFFD];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_69).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_271 as *const u32, __size_: 1 },
            );
            let v_70 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(70);
            let t_272: [u8; 4] = [0xF6, 0xAA, 0xAA, 0xAA];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_70).bytes,
                initializer_list::<u8> { __begin_: &raw const t_272 as *const u8, __size_: 4 },
            );
            let t_273: [u32; 4] = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_70).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_273 as *const u32, __size_: 4 },
            );
            let v_71 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(71);
            let t_274: [u8; 1] = [0xF7];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_71).bytes,
                initializer_list::<u8> { __begin_: &raw const t_274 as *const u8, __size_: 1 },
            );
            let t_275: [u32; 1] = [0xFFFD];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_71).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_275 as *const u32, __size_: 1 },
            );
            let v_72 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(72);
            let t_276: [u8; 4] = [0xF7, 0xAA, 0xAA, 0xAA];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_72).bytes,
                initializer_list::<u8> { __begin_: &raw const t_276 as *const u8, __size_: 4 },
            );
            let t_277: [u32; 4] = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_72).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_277 as *const u32, __size_: 4 },
            );
            let v_73 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(73);
            let t_278: [u8; 1] = [0xF8];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_73).bytes,
                initializer_list::<u8> { __begin_: &raw const t_278 as *const u8, __size_: 1 },
            );
            let t_279: [u32; 1] = [0xFFFD];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_73).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_279 as *const u32, __size_: 1 },
            );
            let v_74 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(74);
            let t_280: [u8; 4] = [0xF8, 0xAA, 0xAA, 0xAA];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_74).bytes,
                initializer_list::<u8> { __begin_: &raw const t_280 as *const u8, __size_: 4 },
            );
            let t_281: [u32; 4] = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_74).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_281 as *const u32, __size_: 4 },
            );
            let v_75 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(75);
            let t_282: [u8; 1] = [0xF9];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_75).bytes,
                initializer_list::<u8> { __begin_: &raw const t_282 as *const u8, __size_: 1 },
            );
            let t_283: [u32; 1] = [0xFFFD];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_75).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_283 as *const u32, __size_: 1 },
            );
            let v_76 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(76);
            let t_284: [u8; 4] = [0xF9, 0xAA, 0xAA, 0xAA];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_76).bytes,
                initializer_list::<u8> { __begin_: &raw const t_284 as *const u8, __size_: 4 },
            );
            let t_285: [u32; 4] = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_76).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_285 as *const u32, __size_: 4 },
            );
            let v_77 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(77);
            let t_286: [u8; 1] = [0xFA];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_77).bytes,
                initializer_list::<u8> { __begin_: &raw const t_286 as *const u8, __size_: 1 },
            );
            let t_287: [u32; 1] = [0xFFFD];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_77).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_287 as *const u32, __size_: 1 },
            );
            let v_78 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(78);
            let t_288: [u8; 4] = [0xFA, 0xAA, 0xAA, 0xAA];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_78).bytes,
                initializer_list::<u8> { __begin_: &raw const t_288 as *const u8, __size_: 4 },
            );
            let t_289: [u32; 4] = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_78).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_289 as *const u32, __size_: 4 },
            );
            let v_79 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(79);
            let t_290: [u8; 1] = [0xFB];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_79).bytes,
                initializer_list::<u8> { __begin_: &raw const t_290 as *const u8, __size_: 1 },
            );
            let t_291: [u32; 1] = [0xFFFD];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_79).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_291 as *const u32, __size_: 1 },
            );
            let v_80 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(80);
            let t_292: [u8; 4] = [0xFB, 0xAA, 0xAA, 0xAA];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_80).bytes,
                initializer_list::<u8> { __begin_: &raw const t_292 as *const u8, __size_: 4 },
            );
            let t_293: [u32; 4] = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_80).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_293 as *const u32, __size_: 4 },
            );
            let v_81 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(81);
            let t_294: [u8; 1] = [0xFC];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_81).bytes,
                initializer_list::<u8> { __begin_: &raw const t_294 as *const u8, __size_: 1 },
            );
            let t_295: [u32; 1] = [0xFFFD];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_81).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_295 as *const u32, __size_: 1 },
            );
            let v_82 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(82);
            let t_296: [u8; 4] = [0xFC, 0xAA, 0xAA, 0xAA];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_82).bytes,
                initializer_list::<u8> { __begin_: &raw const t_296 as *const u8, __size_: 4 },
            );
            let t_297: [u32; 4] = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_82).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_297 as *const u32, __size_: 4 },
            );
            let v_83 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(83);
            let t_298: [u8; 1] = [0xFD];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_83).bytes,
                initializer_list::<u8> { __begin_: &raw const t_298 as *const u8, __size_: 1 },
            );
            let t_299: [u32; 1] = [0xFFFD];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_83).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_299 as *const u32, __size_: 1 },
            );
            let v_84 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(84);
            let t_300: [u8; 4] = [0xFD, 0xAA, 0xAA, 0xAA];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_84).bytes,
                initializer_list::<u8> { __begin_: &raw const t_300 as *const u8, __size_: 4 },
            );
            let t_301: [u32; 4] = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_84).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_301 as *const u32, __size_: 4 },
            );
            let v_85 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(85);
            let t_302: [u8; 1] = [0xFE];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_85).bytes,
                initializer_list::<u8> { __begin_: &raw const t_302 as *const u8, __size_: 1 },
            );
            let t_303: [u32; 1] = [0xFFFD];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_85).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_303 as *const u32, __size_: 1 },
            );
            let v_86 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(86);
            let t_304: [u8; 4] = [0xFE, 0xAA, 0xAA, 0xAA];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_86).bytes,
                initializer_list::<u8> { __begin_: &raw const t_304 as *const u8, __size_: 4 },
            );
            let t_305: [u32; 4] = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_86).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_305 as *const u32, __size_: 4 },
            );
            let v_87 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(87);
            let t_306: [u8; 1] = [0xFF];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_87).bytes,
                initializer_list::<u8> { __begin_: &raw const t_306 as *const u8, __size_: 1 },
            );
            let t_307: [u32; 1] = [0xFFFD];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_87).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_307 as *const u32, __size_: 1 },
            );
            let v_88 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(88);
            let t_308: [u8; 4] = [0xFF, 0xAA, 0xAA, 0xAA];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_88).bytes,
                initializer_list::<u8> { __begin_: &raw const t_308 as *const u8, __size_: 4 },
            );
            let t_309: [u32; 4] = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_88).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_309 as *const u32, __size_: 4 },
            );
            let v_89 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(89);
            let t_310: [u8; 2] = [0xC0, 0xAF];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_89).bytes,
                initializer_list::<u8> { __begin_: &raw const t_310 as *const u8, __size_: 2 },
            );
            let t_311: [u32; 2] = [0xFFFD, 0xFFFD];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_89).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_311 as *const u32, __size_: 2 },
            );
            let v_90 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(90);
            let t_312: [u8; 3] = [0xE0, 0x80, 0xAF];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_90).bytes,
                initializer_list::<u8> { __begin_: &raw const t_312 as *const u8, __size_: 3 },
            );
            let t_313: [u32; 3] = [0xFFFD, 0xFFFD, 0xFFFD];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_90).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_313 as *const u32, __size_: 3 },
            );
            let v_91 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(91);
            let t_314: [u8; 4] = [0xF0, 0x80, 0x80, 0xAF];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_91).bytes,
                initializer_list::<u8> { __begin_: &raw const t_314 as *const u8, __size_: 4 },
            );
            let t_315: [u32; 4] = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_91).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_315 as *const u32, __size_: 4 },
            );
            let v_92 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(92);
            let t_316: [u8; 5] = [0xF8, 0x80, 0x80, 0x80, 0xAF];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_92).bytes,
                initializer_list::<u8> { __begin_: &raw const t_316 as *const u8, __size_: 5 },
            );
            let t_317: [u32; 5] = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_92).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_317 as *const u32, __size_: 5 },
            );
            let v_93 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(93);
            let t_318: [u8; 6] = [0xFC, 0x80, 0x80, 0x80, 0x80, 0xAF];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_93).bytes,
                initializer_list::<u8> { __begin_: &raw const t_318 as *const u8, __size_: 6 },
            );
            let t_319: [u32; 6] = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_93).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_319 as *const u32, __size_: 6 },
            );
            let v_94 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(94);
            let t_320: [u8; 2] = [0xC1, 0xBF];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_94).bytes,
                initializer_list::<u8> { __begin_: &raw const t_320 as *const u8, __size_: 2 },
            );
            let t_321: [u32; 2] = [0xFFFD, 0xFFFD];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_94).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_321 as *const u32, __size_: 2 },
            );
            let v_95 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(95);
            let t_322: [u8; 3] = [0xE0, 0x9F, 0xBF];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_95).bytes,
                initializer_list::<u8> { __begin_: &raw const t_322 as *const u8, __size_: 3 },
            );
            let t_323: [u32; 3] = [0xFFFD, 0xFFFD, 0xFFFD];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_95).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_323 as *const u32, __size_: 3 },
            );
            let v_96 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(96);
            let t_324: [u8; 4] = [0xF0, 0x8F, 0xBF, 0xBF];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_96).bytes,
                initializer_list::<u8> { __begin_: &raw const t_324 as *const u8, __size_: 4 },
            );
            let t_325: [u32; 4] = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_96).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_325 as *const u32, __size_: 4 },
            );
            let v_97 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(97);
            let t_326: [u8; 5] = [0xF8, 0x87, 0xBF, 0xBF, 0xBF];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_97).bytes,
                initializer_list::<u8> { __begin_: &raw const t_326 as *const u8, __size_: 5 },
            );
            let t_327: [u32; 5] = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_97).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_327 as *const u32, __size_: 5 },
            );
            let v_98 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(98);
            let t_328: [u8; 6] = [0xFC, 0x83, 0xBF, 0xBF, 0xBF, 0xBF];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_98).bytes,
                initializer_list::<u8> { __begin_: &raw const t_328 as *const u8, __size_: 6 },
            );
            let t_329: [u32; 6] = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_98).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_329 as *const u32, __size_: 6 },
            );
            let v_99 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(99);
            let t_330: [u8; 2] = [0xC0, 0x80];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_99).bytes,
                initializer_list::<u8> { __begin_: &raw const t_330 as *const u8, __size_: 2 },
            );
            let t_331: [u32; 2] = [0xFFFD, 0xFFFD];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_99).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_331 as *const u32, __size_: 2 },
            );
            let v_100 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(100);
            let t_332: [u8; 3] = [0xE0, 0x80, 0x80];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_100).bytes,
                initializer_list::<u8> { __begin_: &raw const t_332 as *const u8, __size_: 3 },
            );
            let t_333: [u32; 3] = [0xFFFD, 0xFFFD, 0xFFFD];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_100).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_333 as *const u32, __size_: 3 },
            );
            let v_101 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(101);
            let t_334: [u8; 4] = [0xF0, 0x80, 0x80, 0x80];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_101).bytes,
                initializer_list::<u8> { __begin_: &raw const t_334 as *const u8, __size_: 4 },
            );
            let t_335: [u32; 4] = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_101).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_335 as *const u32, __size_: 4 },
            );
            let v_102 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(102);
            let t_336: [u8; 5] = [0xF8, 0x80, 0x80, 0x80, 0x80];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_102).bytes,
                initializer_list::<u8> { __begin_: &raw const t_336 as *const u8, __size_: 5 },
            );
            let t_337: [u32; 5] = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_102).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_337 as *const u32, __size_: 5 },
            );
            let v_103 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(103);
            let t_338: [u8; 6] = [0xFC, 0x80, 0x80, 0x80, 0x80, 0x80];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_103).bytes,
                initializer_list::<u8> { __begin_: &raw const t_338 as *const u8, __size_: 6 },
            );
            let t_339: [u32; 6] = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_103).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_339 as *const u32, __size_: 6 },
            );
            let v_104 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(104);
            let t_340: [u8; 3] = [0xED, 0xA0, 0x80];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_104).bytes,
                initializer_list::<u8> { __begin_: &raw const t_340 as *const u8, __size_: 3 },
            );
            let t_341: [u32; 3] = [0xFFFD, 0xFFFD, 0xFFFD];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_104).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_341 as *const u32, __size_: 3 },
            );
            let v_105 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(105);
            let t_342: [u8; 3] = [0xED, 0xA0, 0x80];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_105).bytes,
                initializer_list::<u8> { __begin_: &raw const t_342 as *const u8, __size_: 3 },
            );
            let t_343: [u32; 3] = [0xFFFD, 0xFFFD, 0xFFFD];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_105).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_343 as *const u32, __size_: 3 },
            );
            let v_106 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(106);
            let t_344: [u8; 3] = [0xED, 0xAD, 0xBF];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_106).bytes,
                initializer_list::<u8> { __begin_: &raw const t_344 as *const u8, __size_: 3 },
            );
            let t_345: [u32; 3] = [0xFFFD, 0xFFFD, 0xFFFD];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_106).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_345 as *const u32, __size_: 3 },
            );
            let v_107 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(107);
            let t_346: [u8; 3] = [0xED, 0xAE, 0x80];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_107).bytes,
                initializer_list::<u8> { __begin_: &raw const t_346 as *const u8, __size_: 3 },
            );
            let t_347: [u32; 3] = [0xFFFD, 0xFFFD, 0xFFFD];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_107).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_347 as *const u32, __size_: 3 },
            );
            let v_108 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(108);
            let t_348: [u8; 3] = [0xED, 0xAF, 0xBF];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_108).bytes,
                initializer_list::<u8> { __begin_: &raw const t_348 as *const u8, __size_: 3 },
            );
            let t_349: [u32; 3] = [0xFFFD, 0xFFFD, 0xFFFD];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_108).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_349 as *const u32, __size_: 3 },
            );
            let v_109 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(109);
            let t_350: [u8; 3] = [0xED, 0xB0, 0x80];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_109).bytes,
                initializer_list::<u8> { __begin_: &raw const t_350 as *const u8, __size_: 3 },
            );
            let t_351: [u32; 3] = [0xFFFD, 0xFFFD, 0xFFFD];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_109).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_351 as *const u32, __size_: 3 },
            );
            let v_110 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(110);
            let t_352: [u8; 3] = [0xED, 0xBE, 0x80];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_110).bytes,
                initializer_list::<u8> { __begin_: &raw const t_352 as *const u8, __size_: 3 },
            );
            let t_353: [u32; 3] = [0xFFFD, 0xFFFD, 0xFFFD];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_110).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_353 as *const u32, __size_: 3 },
            );
            let v_111 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(111);
            let t_354: [u8; 3] = [0xED, 0xBF, 0xBF];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_111).bytes,
                initializer_list::<u8> { __begin_: &raw const t_354 as *const u8, __size_: 3 },
            );
            let t_355: [u32; 3] = [0xFFFD, 0xFFFD, 0xFFFD];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_111).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_355 as *const u32, __size_: 3 },
            );
            let v_112 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(112);
            let t_356: [u8; 6] = [0xED, 0xA0, 0x80, 0xED, 0xB0, 0x80];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_112).bytes,
                initializer_list::<u8> { __begin_: &raw const t_356 as *const u8, __size_: 6 },
            );
            let t_357: [u32; 6] = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_112).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_357 as *const u32, __size_: 6 },
            );
            let v_113 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(113);
            let t_358: [u8; 6] = [0xED, 0xA0, 0x80, 0xED, 0xBF, 0xBF];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_113).bytes,
                initializer_list::<u8> { __begin_: &raw const t_358 as *const u8, __size_: 6 },
            );
            let t_359: [u32; 6] = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_113).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_359 as *const u32, __size_: 6 },
            );
            let v_114 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(114);
            let t_360: [u8; 6] = [0xED, 0xAD, 0xBF, 0xED, 0xB0, 0x80];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_114).bytes,
                initializer_list::<u8> { __begin_: &raw const t_360 as *const u8, __size_: 6 },
            );
            let t_361: [u32; 6] = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_114).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_361 as *const u32, __size_: 6 },
            );
            let v_115 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(115);
            let t_362: [u8; 6] = [0xED, 0xAD, 0xBF, 0xED, 0xBF, 0xBF];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_115).bytes,
                initializer_list::<u8> { __begin_: &raw const t_362 as *const u8, __size_: 6 },
            );
            let t_363: [u32; 6] = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_115).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_363 as *const u32, __size_: 6 },
            );
            let v_116 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(116);
            let t_364: [u8; 6] = [0xED, 0xAE, 0x80, 0xED, 0xB0, 0x80];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_116).bytes,
                initializer_list::<u8> { __begin_: &raw const t_364 as *const u8, __size_: 6 },
            );
            let t_365: [u32; 6] = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_116).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_365 as *const u32, __size_: 6 },
            );
            let v_117 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(117);
            let t_366: [u8; 6] = [0xED, 0xAE, 0x80, 0xED, 0xBF, 0xBF];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_117).bytes,
                initializer_list::<u8> { __begin_: &raw const t_366 as *const u8, __size_: 6 },
            );
            let t_367: [u32; 6] = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_117).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_367 as *const u32, __size_: 6 },
            );
            let v_118 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(118);
            let t_368: [u8; 6] = [0xED, 0xAF, 0xBF, 0xED, 0xB0, 0x80];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_118).bytes,
                initializer_list::<u8> { __begin_: &raw const t_368 as *const u8, __size_: 6 },
            );
            let t_369: [u32; 6] = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_118).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_369 as *const u32, __size_: 6 },
            );
            let v_119 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(119);
            let t_370: [u8; 6] = [0xED, 0xAF, 0xBF, 0xED, 0xBF, 0xBF];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_119).bytes,
                initializer_list::<u8> { __begin_: &raw const t_370 as *const u8, __size_: 6 },
            );
            let t_371: [u32; 6] = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_119).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_371 as *const u32, __size_: 6 },
            );
            let v_120 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(120);
            let t_372: [u8; 2] = [0xED, 0xA0];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_120).bytes,
                initializer_list::<u8> { __begin_: &raw const t_372 as *const u8, __size_: 2 },
            );
            let t_373: [u32; 2] = [0xFFFD, 0xFFFD];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_120).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_373 as *const u32, __size_: 2 },
            );
            let v_121 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(121);
            let t_374: [u8; 2] = [0xED, 0xA0];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_121).bytes,
                initializer_list::<u8> { __begin_: &raw const t_374 as *const u8, __size_: 2 },
            );
            let t_375: [u32; 2] = [0xFFFD, 0xFFFD];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_121).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_375 as *const u32, __size_: 2 },
            );
            let v_122 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(122);
            let t_376: [u8; 2] = [0xED, 0xAD];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_122).bytes,
                initializer_list::<u8> { __begin_: &raw const t_376 as *const u8, __size_: 2 },
            );
            let t_377: [u32; 2] = [0xFFFD, 0xFFFD];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_122).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_377 as *const u32, __size_: 2 },
            );
            let v_123 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(123);
            let t_378: [u8; 2] = [0xED, 0xAE];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_123).bytes,
                initializer_list::<u8> { __begin_: &raw const t_378 as *const u8, __size_: 2 },
            );
            let t_379: [u32; 2] = [0xFFFD, 0xFFFD];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_123).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_379 as *const u32, __size_: 2 },
            );
            let v_124 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(124);
            let t_380: [u8; 2] = [0xED, 0xAF];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_124).bytes,
                initializer_list::<u8> { __begin_: &raw const t_380 as *const u8, __size_: 2 },
            );
            let t_381: [u32; 2] = [0xFFFD, 0xFFFD];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_124).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_381 as *const u32, __size_: 2 },
            );
            let v_125 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(125);
            let t_382: [u8; 2] = [0xED, 0xB0];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_125).bytes,
                initializer_list::<u8> { __begin_: &raw const t_382 as *const u8, __size_: 2 },
            );
            let t_383: [u32; 2] = [0xFFFD, 0xFFFD];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_125).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_383 as *const u32, __size_: 2 },
            );
            let v_126 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(126);
            let t_384: [u8; 2] = [0xED, 0xBE];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_126).bytes,
                initializer_list::<u8> { __begin_: &raw const t_384 as *const u8, __size_: 2 },
            );
            let t_385: [u32; 2] = [0xFFFD, 0xFFFD];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_126).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_385 as *const u32, __size_: 2 },
            );
            let v_127 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(127);
            let t_386: [u8; 2] = [0xED, 0xBF];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_127).bytes,
                initializer_list::<u8> { __begin_: &raw const t_386 as *const u8, __size_: 2 },
            );
            let t_387: [u32; 2] = [0xFFFD, 0xFFFD];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_127).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_387 as *const u32, __size_: 2 },
            );
            let v_128 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(128);
            let t_388: [u8; 3] = [0xEF, 0xBF, 0xBE];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_128).bytes,
                initializer_list::<u8> { __begin_: &raw const t_388 as *const u8, __size_: 3 },
            );
            let t_389: [u32; 1] = [0xFFFE];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_128).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_389 as *const u32, __size_: 1 },
            );
            let v_129 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(129);
            let t_390: [u8; 3] = [0xEF, 0xBF, 0xBF];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_129).bytes,
                initializer_list::<u8> { __begin_: &raw const t_390 as *const u8, __size_: 3 },
            );
            let t_391: [u32; 1] = [0xFFFF];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_129).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_391 as *const u32, __size_: 1 },
            );
            let v_130 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(130);
            let t_392: [u8; 96] = [
                0xEF, 0xB7, 0x90, 0xEF, 0xB7, 0x91, 0xEF, 0xB7, 0x92, 0xEF, 0xB7, 0x93, 0xEF, 0xB7, 0x94, 0xEF, 0xB7,
                0x95, 0xEF, 0xB7, 0x96, 0xEF, 0xB7, 0x97, 0xEF, 0xB7, 0x98, 0xEF, 0xB7, 0x99, 0xEF, 0xB7, 0x9A, 0xEF,
                0xB7, 0x9B, 0xEF, 0xB7, 0x9C, 0xEF, 0xB7, 0x9D, 0xEF, 0xB7, 0x9E, 0xEF, 0xB7, 0x9F, 0xEF, 0xB7, 0xA0,
                0xEF, 0xB7, 0xA1, 0xEF, 0xB7, 0xA2, 0xEF, 0xB7, 0xA3, 0xEF, 0xB7, 0xA4, 0xEF, 0xB7, 0xA5, 0xEF, 0xB7,
                0xA6, 0xEF, 0xB7, 0xA7, 0xEF, 0xB7, 0xA8, 0xEF, 0xB7, 0xA9, 0xEF, 0xB7, 0xAA, 0xEF, 0xB7, 0xAB, 0xEF,
                0xB7, 0xAC, 0xEF, 0xB7, 0xAD, 0xEF, 0xB7, 0xAE, 0xEF, 0xB7, 0xAF,
            ];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_130).bytes,
                initializer_list::<u8> { __begin_: &raw const t_392 as *const u8, __size_: 96 },
            );
            let t_393: [u32; 32] = [
                0xFDD0, 0xFDD1, 0xFDD2, 0xFDD3, 0xFDD4, 0xFDD5, 0xFDD6, 0xFDD7, 0xFDD8, 0xFDD9, 0xFDDA, 0xFDDB, 0xFDDC,
                0xFDDD, 0xFDDE, 0xFDDF, 0xFDE0, 0xFDE1, 0xFDE2, 0xFDE3, 0xFDE4, 0xFDE5, 0xFDE6, 0xFDE7, 0xFDE8, 0xFDE9,
                0xFDEA, 0xFDEB, 0xFDEC, 0xFDED, 0xFDEE, 0xFDEF,
            ];
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_130).unicode_expected,
                initializer_list::<u32> { __begin_: &raw const t_393 as *const u32, __size_: 32 },
            );
            let v_131 = (data
                as *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase)
                .add(131);
            let t_394: [u8; 64] = [
                0xF0, 0x9F, 0xBF, 0xBE, 0xF0, 0x9F, 0xBF, 0xBF, 0xF0, 0xAF, 0xBF, 0xBE, 0xF0, 0xAF, 0xBF, 0xBF, 0xF0,
                0xBF, 0xBF, 0xBE, 0xF0, 0xBF, 0xBF, 0xBF, 0xF1, 0x8F, 0xBF, 0xBE, 0xF1, 0x8F, 0xBF, 0xBF, 0xF1, 0x9F,
                0xBF, 0xBE, 0xF1, 0x9F, 0xBF, 0xBF, 0xF1, 0xAF, 0xBF, 0xBE, 0xF1, 0xAF, 0xBF, 0xBF, 0xF1, 0xBF, 0xBF,
                0xBE, 0xF1, 0xBF, 0xBF, 0xBF, 0xF2, 0x8F, 0xBF, 0xBE, 0xF2, 0x8F, 0xBF, 0xBF,
            ];
            vector_JsType::__Cr_ctor_T_494ed(
                &raw mut (*v_131).bytes,
                initializer_list::<u8> { __begin_: &raw const t_394 as *const u8, __size_: 64 },
            );
            vector_BigO::__Cr_ctor_T_494ed(
                &raw mut (*v_131).unicode_expected,
                initializer_list::<u32> {
                    __begin_: &[
                        0x1FFFEu32, 0x1FFFF, 0x2FFFE, 0x2FFFF, 0x3FFFE, 0x3FFFF, 0x4FFFE, 0x4FFFF, 0x5FFFE, 0x5FFFF,
                        0x6FFFE, 0x6FFFF, 0x7FFFE, 0x7FFFF, 0x8FFFE, 0x8FFFF,
                    ] as *const [u32; 16] as *const u32,
                    __size_: 16,
                },
            );
        }
        let _data = rt::guard(data);
        for at_1 in rt::each_in(data) {
            rt::local!(test, UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase);
            UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase::ctor(test, at_1);
            let _test = rt::guard(test);
            // For figuring out which test fails:
            rt::fprintf(*stderr.p(), c"test: ".as_ptr(), rt::va!());
            for b in rt::values(
                vector_JsType::begin(&raw mut (*test).bytes).__i_,
                vector_JsType::end(&raw mut (*test).bytes).__i_,
            ) {
                rt::fprintf(*stderr.p(), c"%x ".as_ptr(), rt::va!(b as i32));
            }
            rt::fprintf(*stderr.p(), c"\n".as_ptr(), rt::va!());
            let mut output_normal = vector_BigO::new();
            let _output_normal = rt::guard(&raw mut output_normal);
            DecodeNormally(&raw const (*test).bytes, &raw mut output_normal);
            let _cmp = CmpEQImpl_usize_usize(
                vector_BigO::size(&raw const output_normal),
                vector_BigO::size(&raw const (*test).unicode_expected),
            );
            rt::check!(_cmp, V8_Fatal, c"output_normal.size() == test.unicode_expected.size()");
            for i in 0..vector_BigO::size(&raw const output_normal) {
                let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                    *vector_BigO::op_index(&raw mut output_normal, i),
                    *vector_BigO::op_index(&raw mut (*test).unicode_expected, i),
                );
                rt::check!(_cmp, V8_Fatal, c"output_normal[i] == test.unicode_expected[i]");
            }
            let mut output_incremental = vector_BigO::new();
            let _output_incremental = rt::guard(&raw mut output_incremental);
            DecodeIncrementally(&raw const (*test).bytes, &raw mut output_incremental);
            let _cmp = CmpEQImpl_usize_usize(
                vector_BigO::size(&raw const output_incremental),
                vector_BigO::size(&raw const (*test).unicode_expected),
            );
            rt::check!(_cmp, V8_Fatal, c"output_incremental.size() == test.unicode_expected.size()");
            for i in 0..vector_BigO::size(&raw const output_incremental) {
                let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                    *vector_BigO::op_index(&raw mut output_incremental, i),
                    *vector_BigO::op_index(&raw mut (*test).unicode_expected, i),
                );
                rt::check!(_cmp, V8_Fatal, c"output_incremental[i] == test.unicode_expected[i]");
            }
            let mut output_utf16 = vector_BigO::new();
            let _output_utf16 = rt::guard(&raw mut output_utf16);
            DecodeUtf16(&raw const (*test).bytes, &raw mut output_utf16);
            let _cmp = CmpEQImpl_usize_usize(
                vector_BigO::size(&raw const output_utf16),
                vector_BigO::size(&raw const (*test).unicode_expected),
            );
            rt::check!(_cmp, V8_Fatal, c"output_utf16.size() == test.unicode_expected.size()");
            for i in 0..vector_BigO::size(&raw const output_utf16) {
                let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                    *vector_BigO::op_index(&raw mut output_utf16, i),
                    *vector_BigO::op_index(&raw mut (*test).unicode_expected, i),
                );
                rt::check!(_cmp, V8_Fatal, c"output_utf16[i] == test.unicode_expected[i]");
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_test_info_() {
    *UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b701);
        <basic_string<i8>>::ctor_0(t_1.p(), c"UnicodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/strings/unicode-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    113,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/strings/unicode-unittest.cc".as_ptr(),
                113,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/strings/unicode-unittest.cc".as_ptr(),
                113,
            ),
            unique_ptr_b701::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test>,
                >(TestFactoryImpl::<
                    UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test,
                >::internal_new_da0e8());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

/// Unfortunately, V8 has two UTF-8 decoders. This test checks that they
/// produce the same result. This test was inspired by
/// https://www.cl.cam.ac.uk/~mgk25/ucs/examples/UTF-8-test.txt .
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase {
    pub bytes: vector_JsType,
    pub unicode_expected: vector_BigO,
}

impl rt::Destroy for UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase,
    ) {
        UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase::dtor(this)
    }
}

impl UnicodeTest_IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding_Test_TestBody_TestCase {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        vector_JsType::__Cr_ctor_T_b7b0f(&raw mut (*this).bytes, &raw const (*p1).bytes);
        vector_BigO::__Cr_ctor_T_b7b0f(&raw mut (*this).unicode_expected, &raw const (*p1).unicode_expected);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_BigO::__Cr_dtor_6810b(&raw mut (*this).unicode_expected);
        vector_JsType::__Cr_dtor_6810b(&raw mut (*this).bytes);
    }
}
