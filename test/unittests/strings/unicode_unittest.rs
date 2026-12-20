// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/strings/unicode-unittest.cc

use crate::imports::stderr;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    UniquePtrUnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTest,
    UniquePtrUnicodeTestSurrogateOverrunsBufferTest, UniquePtrUnicodeTestUtf16BufferReuseTest, allocator, make_unique,
};
use crate::lib::string::basic_string;
use crate::lib::vector::{VectorU16Allocator, VectorU32Allocator, VectorWasmType};
use crate::src::base::logging::{check_eq_2, check_eq_3, cmp_eq_impl_13, v8_fatal};
use crate::src::base::vector::{ConstVector, vector_of_2};
use crate::src::strings::unicode::{Utf16, Utf8};
use crate::src::strings::unicode_decoder::{DecoderTraitsUtf8Decoder, Utf8Decoder, Utf8DecoderBase};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{get_test_type_id, make_and_register_test_info};
use crate::third_party::utf8_decoder::utf8_decoder::Utf8DfaDecoder;

pub unsafe fn decode_normally(bytes: *const VectorWasmType, output: *mut VectorU32Allocator) {
    let mut cursor: usize = 0;
    while cursor < VectorWasmType::size(bytes) {
        VectorU32Allocator::push_back_move_move(
            output,
            Utf8::value_of(VectorWasmType::data_const(bytes).add(cursor), VectorWasmType::size(bytes), &raw mut cursor),
        );
    }
}

pub unsafe fn decode_utf16(bytes: *const VectorWasmType, output: *mut VectorU32Allocator) {
    let utf8_data = vector_of_2::<*const VectorWasmType, ConstVector<u8>, *const u8, VectorWasmType>(bytes);
    rt::local!(decoder = Utf8Decoder::construct(utf8_data));
    rt::object!(utf16 = VectorU16Allocator::construct((*decoder).base.utf16_length() as usize));
    Utf8DecoderBase::<Utf8Decoder>::decode_u16::<
        { Utf8DfaDecoder::ACCEPT },
        Utf8DfaDecoder,
        { DecoderTraitsUtf8Decoder::ALLOW_INCOMPLETE_SEQUENCES },
    >(decoder as *mut Utf8DecoderBase<Utf8Decoder>, VectorU16Allocator::data(utf16), utf8_data);
    // Decode back into code points
    let mut i: usize = 0;
    while i < VectorU16Allocator::size(utf16) {
        let b = *VectorU16Allocator::index(utf16, i);
        if Utf16::is_lead_surrogate(b as i32) {
            i += 1;
            VectorU32Allocator::push_back_move_move(
                output,
                Utf16::combine_surrogate_pair(b as u32, *VectorU16Allocator::index(utf16, i) as u32) as u32,
            );
        } else {
            VectorU32Allocator::push_back_move_move(output, b as u32);
        }
        i = i.wrapping_add(1);
    }
}

pub unsafe fn decode_incrementally(bytes: *const VectorWasmType, output: *mut VectorU32Allocator) {
    let mut buffer: u32 = 0;
    let mut state = Utf8DfaDecoder::ACCEPT;
    let mut cursor = VectorWasmType::data_const(bytes);
    let end = VectorWasmType::data_const(bytes).add(VectorWasmType::size(bytes));
    while cursor < end {
        let result = Utf8::value_of_incremental(&raw mut cursor, &raw mut state, &raw mut buffer);
        if result != Utf8::INCOMPLETE {
            VectorU32Allocator::push_back(output, result);
        }
    }
    let result = Utf8::value_of_incremental_finish(&raw mut state);
    if result != Utf8::BUFFER_EMPTY {
        VectorU32Allocator::push_back(output, result);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnicodeTestUtf16BufferReuseTest {
    pub base: Test,
}

impl UnicodeTestUtf16BufferReuseTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Not enough continuation bytes before string ends.
        rt::local!(data, [UnicodeTestUtf16BufferReuseTestTestBodyTestCase; 7]);
        {
            let t: [u8; 1] = [0];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*(data as *mut UnicodeTestUtf16BufferReuseTestTestBodyTestCase)).bytes,
                initializer_list::<u8> { __begin: &raw const t as *const u8, __size: 1 },
            );
            let t_2: [u32; 1] = [0];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*(data as *mut UnicodeTestUtf16BufferReuseTestTestBodyTestCase)).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_2 as *const u32, __size: 1 },
            );
            let v = (data as *mut UnicodeTestUtf16BufferReuseTestTestBodyTestCase).add(1);
            let t_3: [u8; 2] = [0xC2, 0x80];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v).bytes,
                initializer_list::<u8> { __begin: &raw const t_3 as *const u8, __size: 2 },
            );
            let t_4: [u32; 1] = [0x80];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_4 as *const u32, __size: 1 },
            );
            let v_2 = (data as *mut UnicodeTestUtf16BufferReuseTestTestBodyTestCase).add(2);
            let t_5: [u8; 3] = [0xE0, 0xA0, 0x80];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_2).bytes,
                initializer_list::<u8> { __begin: &raw const t_5 as *const u8, __size: 3 },
            );
            let t_6: [u32; 1] = [0x800];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_2).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_6 as *const u32, __size: 1 },
            );
            let v_3 = (data as *mut UnicodeTestUtf16BufferReuseTestTestBodyTestCase).add(3);
            let t_7: [u8; 4] = [0xF0, 0x90, 0x80, 0x80];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_3).bytes,
                initializer_list::<u8> { __begin: &raw const t_7 as *const u8, __size: 4 },
            );
            let t_8: [u32; 1] = [0x10000];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_3).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_8 as *const u32, __size: 1 },
            );
            let v_4 = (data as *mut UnicodeTestUtf16BufferReuseTestTestBodyTestCase).add(4);
            let t_9: [u8; 3] = [0xE0, 0xA0, 0x80];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_4).bytes,
                initializer_list::<u8> { __begin: &raw const t_9 as *const u8, __size: 3 },
            );
            let t_10: [u32; 1] = [0x800];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_4).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_10 as *const u32, __size: 1 },
            );
            let v_5 = (data as *mut UnicodeTestUtf16BufferReuseTestTestBodyTestCase).add(5);
            let t_11: [u8; 2] = [0xC2, 0x80];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_5).bytes,
                initializer_list::<u8> { __begin: &raw const t_11 as *const u8, __size: 2 },
            );
            let t_12: [u32; 1] = [0x80];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_5).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_12 as *const u32, __size: 1 },
            );
            let v_6 = (data as *mut UnicodeTestUtf16BufferReuseTestTestBodyTestCase).add(6);
            let t_13: [u8; 1] = [0];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_6).bytes,
                initializer_list::<u8> { __begin: &raw const t_13 as *const u8, __size: 1 },
            );
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_6).unicode_expected,
                initializer_list::<u32> { __begin: &[0u32] as *const [u32; 1] as *const u32, __size: 1 },
            );
        }
        let _data = rt::guard(data);
        for at_1 in rt::each_in(data) {
            rt::object!(test = UnicodeTestUtf16BufferReuseTestTestBodyTestCase::construct_copy(at_1));
            // For figuring out which test fails:
            rt::fprintf(*stderr.p(), c"test: ".as_ptr(), rt::va!());
            for b in rt::values(
                VectorWasmType::begin(&raw mut (*test).bytes).__i,
                VectorWasmType::end(&raw mut (*test).bytes).__i,
            ) {
                rt::fprintf(*stderr.p(), c"%x ".as_ptr(), rt::va!(b as i32));
            }
            rt::fprintf(*stderr.p(), c"\n".as_ptr(), rt::va!());
            rt::scoped!(VectorU32Allocator, output_utf16 = VectorU32Allocator::new());
            decode_utf16(&raw const (*test).bytes, &raw mut output_utf16);
            check_eq_3!(
                VectorU32Allocator::size(&raw const output_utf16),
                VectorU32Allocator::size(&raw const (*test).unicode_expected),
                c"output_utf16.size() == test.unicode_expected.size()"
            );
            for i in 0..VectorU32Allocator::size(&raw const output_utf16) {
                check_eq_2!(
                    *VectorU32Allocator::index(&raw mut output_utf16, i),
                    *VectorU32Allocator::index(&raw mut (*test).unicode_expected, i),
                    c"output_utf16[i] == test.unicode_expected[i]"
                );
            }
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrUnicodeTestUtf16BufferReuseTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"UnicodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Utf16BufferReuse".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/strings/unicode-unittest.cc".as_ptr(),
                70,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/strings/unicode-unittest.cc".as_ptr(),
                70,
            ),
            UniquePtrUnicodeTestUtf16BufferReuseTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<UnicodeTestUtf16BufferReuseTest>>(
                    TestFactoryImplVtable::<UnicodeTestUtf16BufferReuseTest>::new_unicode_test_utf16_buffer_reuse_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

/// Not enough continuation bytes before string ends.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnicodeTestUtf16BufferReuseTestTestBodyTestCase {
    pub bytes: VectorWasmType,
    pub unicode_expected: VectorU32Allocator,
}

impl UnicodeTestUtf16BufferReuseTestTestBodyTestCase {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        VectorWasmType::construct_copy_vector(&raw mut (*this).bytes, &raw const (*p1).bytes);
        VectorU32Allocator::construct_copy(&raw mut (*this).unicode_expected, &raw const (*p1).unicode_expected);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorU32Allocator::destroy(&raw mut (*this).unicode_expected);
        VectorWasmType::destroy(&raw mut (*this).bytes);
    }
}

impl rt::Destroy for UnicodeTestUtf16BufferReuseTestTestBodyTestCase {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnicodeTestUtf16BufferReuseTestTestBodyTestCase) {
        UnicodeTestUtf16BufferReuseTestTestBodyTestCase::destroy(this)
    }
}

impl UnicodeTestUtf16BufferReuseTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const UNICODE_TEST_UTF16_BUFFER_REUSE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnicodeTestUtf16BufferReuseTestVtable {
    pub destroy: unsafe fn(*mut UnicodeTestUtf16BufferReuseTest),
    pub delete: unsafe fn(*mut UnicodeTestUtf16BufferReuseTest),
    pub set_up: unsafe fn(*mut UnicodeTestUtf16BufferReuseTest),
    pub tear_down: unsafe fn(*mut UnicodeTestUtf16BufferReuseTest),
    pub test_body: unsafe fn(*mut UnicodeTestUtf16BufferReuseTest),
    pub setup: unsafe fn(*mut UnicodeTestUtf16BufferReuseTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static UNICODE_TEST_UTF16_BUFFER_REUSE_TEST_VTABLE: rt::Const<
    (rt::VTable<UnicodeTestUtf16BufferReuseTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnicodeTestUtf16BufferReuseTestVtable {
        destroy: UnicodeTestUtf16BufferReuseTest::destroy,
        delete: |p0| unsafe {
            UnicodeTestUtf16BufferReuseTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: UnicodeTestUtf16BufferReuseTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnicodeTestSurrogateOverrunsBufferTest {
    pub base: Test,
}

impl UnicodeTestSurrogateOverrunsBufferTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(VectorU32Allocator, output_utf16 = VectorU32Allocator::new());
        // Not enough continuation bytes before string ends.
        {
            let mut t = rt::room!([u8; 6]);
            rt::temp!(t_2, VectorWasmType);
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                t_2.p(),
                initializer_list::<u8> {
                    __begin: {
                        t = [0, 0xF0, 0x90, 0x80, 0x80, 0];
                        &raw const t
                    } as *const u8,
                    __size: 6,
                },
            );
            decode_utf16(t_2.live(), &raw mut output_utf16);
        }
        let _cmp = cmp_eq_impl_13::<u32, i32>(*VectorU32Allocator::index(&raw mut output_utf16, 0), 0);
        rt::check!(_cmp, v8_fatal, c"output_utf16[0] == 0x00");
        let _cmp = cmp_eq_impl_13::<u32, i32>(*VectorU32Allocator::index(&raw mut output_utf16, 1), 0x10000);
        rt::check!(_cmp, v8_fatal, c"output_utf16[1] == 0x10000");
        let _cmp = cmp_eq_impl_13::<u32, i32>(*VectorU32Allocator::index(&raw mut output_utf16, 0), 0);
        rt::check!(_cmp, v8_fatal, c"output_utf16[0] == 0x00");
    }
}

pub static UNICODE_TEST_SURROGATE_OVERRUNS_BUFFER_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_unicode_test_surrogate_overruns_buffer_test_test_info() {
    *UNICODE_TEST_SURROGATE_OVERRUNS_BUFFER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrUnicodeTestSurrogateOverrunsBufferTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"UnicodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SurrogateOverrunsBuffer".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/strings/unicode-unittest.cc".as_ptr(),
                104,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/strings/unicode-unittest.cc".as_ptr(),
                104,
            ),
            UniquePtrUnicodeTestSurrogateOverrunsBufferTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<UnicodeTestSurrogateOverrunsBufferTest>>(TestFactoryImplVtable::<UnicodeTestSurrogateOverrunsBufferTest>::new_unicode_test_surrogate_overruns_buffer_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnicodeTestSurrogateOverrunsBufferTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const UNICODE_TEST_SURROGATE_OVERRUNS_BUFFER_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnicodeTestSurrogateOverrunsBufferTestVtable {
    pub destroy: unsafe fn(*mut UnicodeTestSurrogateOverrunsBufferTest),
    pub delete: unsafe fn(*mut UnicodeTestSurrogateOverrunsBufferTest),
    pub set_up: unsafe fn(*mut UnicodeTestSurrogateOverrunsBufferTest),
    pub tear_down: unsafe fn(*mut UnicodeTestSurrogateOverrunsBufferTest),
    pub test_body: unsafe fn(*mut UnicodeTestSurrogateOverrunsBufferTest),
    pub setup: unsafe fn(*mut UnicodeTestSurrogateOverrunsBufferTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static UNICODE_TEST_SURROGATE_OVERRUNS_BUFFER_TEST_VTABLE: rt::Const<(
    rt::VTable<UnicodeTestSurrogateOverrunsBufferTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnicodeTestSurrogateOverrunsBufferTestVtable {
        destroy: UnicodeTestSurrogateOverrunsBufferTest::destroy,
        delete: |p0| unsafe {
            UnicodeTestSurrogateOverrunsBufferTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: UnicodeTestSurrogateOverrunsBufferTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTest {
    pub base: Test,
}

impl UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTest {
    pub unsafe fn test_body(this: *mut Self) {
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
        rt::local!(data, [UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase; 132]);
        {
            let t: [u8; 11] = [0xCE, 0xBA, 0xE1, 0xBD, 0xB9, 0xCF, 0x83, 0xCE, 0xBC, 0xCE, 0xB5];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*(data
                    as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase))
                    .bytes,
                initializer_list::<u8> { __begin: &raw const t as *const u8, __size: 11 },
            );
            let t_2: [u32; 5] = [0x3BA, 0x1F79, 0x3C3, 0x3BC, 0x3B5];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*(data
                    as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase))
                    .unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_2 as *const u32, __size: 5 },
            );
            let v = (data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(1);
            let t_3: [u8; 1] = [0];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v).bytes,
                initializer_list::<u8> { __begin: &raw const t_3 as *const u8, __size: 1 },
            );
            let t_4: [u32; 1] = [0];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_4 as *const u32, __size: 1 },
            );
            let v_2 = (data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(2);
            let t_5: [u8; 2] = [0xC2, 0x80];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_2).bytes,
                initializer_list::<u8> { __begin: &raw const t_5 as *const u8, __size: 2 },
            );
            let t_6: [u32; 1] = [0x80];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_2).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_6 as *const u32, __size: 1 },
            );
            let v_3 = (data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(3);
            let t_7: [u8; 3] = [0xE0, 0xA0, 0x80];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_3).bytes,
                initializer_list::<u8> { __begin: &raw const t_7 as *const u8, __size: 3 },
            );
            let t_8: [u32; 1] = [0x800];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_3).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_8 as *const u32, __size: 1 },
            );
            let v_4 = (data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(4);
            let t_9: [u8; 4] = [0xF0, 0x90, 0x80, 0x80];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_4).bytes,
                initializer_list::<u8> { __begin: &raw const t_9 as *const u8, __size: 4 },
            );
            let t_10: [u32; 1] = [0x10000];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_4).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_10 as *const u32, __size: 1 },
            );
            let v_5 = (data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(5);
            let t_11: [u8; 5] = [0xF8, 0x88, 0x80, 0x80, 0x80];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_5).bytes,
                initializer_list::<u8> { __begin: &raw const t_11 as *const u8, __size: 5 },
            );
            let t_12: [u32; 5] = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_5).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_12 as *const u32, __size: 5 },
            );
            let v_6 = (data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(6);
            let t_13: [u8; 6] = [0xFC, 0x84, 0x80, 0x80, 0x80, 0x80];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_6).bytes,
                initializer_list::<u8> { __begin: &raw const t_13 as *const u8, __size: 6 },
            );
            let t_14: [u32; 6] = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_6).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_14 as *const u32, __size: 6 },
            );
            let v_7 = (data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(7);
            let t_15: [u8; 1] = [0x7F];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_7).bytes,
                initializer_list::<u8> { __begin: &raw const t_15 as *const u8, __size: 1 },
            );
            let t_16: [u32; 1] = [0x7F];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_7).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_16 as *const u32, __size: 1 },
            );
            let v_8 = (data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(8);
            let t_17: [u8; 2] = [0xDF, 0xBF];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_8).bytes,
                initializer_list::<u8> { __begin: &raw const t_17 as *const u8, __size: 2 },
            );
            let t_18: [u32; 1] = [0x7FF];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_8).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_18 as *const u32, __size: 1 },
            );
            let v_9 = (data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(9);
            let t_19: [u8; 3] = [0xEF, 0xBF, 0xBF];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_9).bytes,
                initializer_list::<u8> { __begin: &raw const t_19 as *const u8, __size: 3 },
            );
            let t_20: [u32; 1] = [0xFFFF];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_9).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_20 as *const u32, __size: 1 },
            );
            let v_10 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(10);
            let t_21: [u8; 4] = [0xF7, 0xBF, 0xBF, 0xBF];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_10).bytes,
                initializer_list::<u8> { __begin: &raw const t_21 as *const u8, __size: 4 },
            );
            let t_22: [u32; 4] = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_10).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_22 as *const u32, __size: 4 },
            );
            let v_11 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(11);
            let t_23: [u8; 5] = [0xFB, 0xBF, 0xBF, 0xBF, 0xBF];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_11).bytes,
                initializer_list::<u8> { __begin: &raw const t_23 as *const u8, __size: 5 },
            );
            let t_24: [u32; 5] = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_11).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_24 as *const u32, __size: 5 },
            );
            let v_12 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(12);
            let t_25: [u8; 6] = [0xFD, 0xBF, 0xBF, 0xBF, 0xBF, 0xBF];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_12).bytes,
                initializer_list::<u8> { __begin: &raw const t_25 as *const u8, __size: 6 },
            );
            let t_26: [u32; 6] = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_12).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_26 as *const u32, __size: 6 },
            );
            let v_13 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(13);
            let t_27: [u8; 3] = [0xED, 0x9F, 0xBF];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_13).bytes,
                initializer_list::<u8> { __begin: &raw const t_27 as *const u8, __size: 3 },
            );
            let t_28: [u32; 1] = [0xD7FF];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_13).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_28 as *const u32, __size: 1 },
            );
            let v_14 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(14);
            let t_29: [u8; 3] = [0xEE, 0x80, 0x80];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_14).bytes,
                initializer_list::<u8> { __begin: &raw const t_29 as *const u8, __size: 3 },
            );
            let t_30: [u32; 1] = [0xE000];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_14).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_30 as *const u32, __size: 1 },
            );
            let v_15 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(15);
            let t_31: [u8; 3] = [0xEF, 0xBF, 0xBD];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_15).bytes,
                initializer_list::<u8> { __begin: &raw const t_31 as *const u8, __size: 3 },
            );
            let t_32: [u32; 1] = [0xFFFD];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_15).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_32 as *const u32, __size: 1 },
            );
            let v_16 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(16);
            let t_33: [u8; 4] = [0xF4, 0x8F, 0xBF, 0xBF];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_16).bytes,
                initializer_list::<u8> { __begin: &raw const t_33 as *const u8, __size: 4 },
            );
            let t_34: [u32; 1] = [0x10FFFF];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_16).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_34 as *const u32, __size: 1 },
            );
            let v_17 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(17);
            let t_35: [u8; 4] = [0xF4, 0x90, 0x80, 0x80];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_17).bytes,
                initializer_list::<u8> { __begin: &raw const t_35 as *const u8, __size: 4 },
            );
            let t_36: [u32; 4] = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_17).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_36 as *const u32, __size: 4 },
            );
            let v_18 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(18);
            let t_37: [u8; 1] = [0x80];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_18).bytes,
                initializer_list::<u8> { __begin: &raw const t_37 as *const u8, __size: 1 },
            );
            let t_38: [u32; 1] = [0xFFFD];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_18).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_38 as *const u32, __size: 1 },
            );
            let v_19 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(19);
            let t_39: [u8; 1] = [0xBF];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_19).bytes,
                initializer_list::<u8> { __begin: &raw const t_39 as *const u8, __size: 1 },
            );
            let t_40: [u32; 1] = [0xFFFD];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_19).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_40 as *const u32, __size: 1 },
            );
            let v_20 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(20);
            let t_41: [u8; 2] = [0x80, 0xBF];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_20).bytes,
                initializer_list::<u8> { __begin: &raw const t_41 as *const u8, __size: 2 },
            );
            let t_42: [u32; 2] = [0xFFFD, 0xFFFD];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_20).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_42 as *const u32, __size: 2 },
            );
            let v_21 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(21);
            let t_43: [u8; 3] = [0x80, 0xBF, 0x80];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_21).bytes,
                initializer_list::<u8> { __begin: &raw const t_43 as *const u8, __size: 3 },
            );
            let t_44: [u32; 3] = [0xFFFD, 0xFFFD, 0xFFFD];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_21).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_44 as *const u32, __size: 3 },
            );
            let v_22 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(22);
            let t_45: [u8; 4] = [0x80, 0xBF, 0x80, 0xBF];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_22).bytes,
                initializer_list::<u8> { __begin: &raw const t_45 as *const u8, __size: 4 },
            );
            let t_46: [u32; 4] = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_22).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_46 as *const u32, __size: 4 },
            );
            let v_23 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(23);
            let t_47: [u8; 5] = [0x80, 0xBF, 0x80, 0xBF, 0x80];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_23).bytes,
                initializer_list::<u8> { __begin: &raw const t_47 as *const u8, __size: 5 },
            );
            let t_48: [u32; 5] = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_23).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_48 as *const u32, __size: 5 },
            );
            let v_24 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(24);
            let t_49: [u8; 6] = [0x80, 0xBF, 0x80, 0xBF, 0x80, 0xBF];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_24).bytes,
                initializer_list::<u8> { __begin: &raw const t_49 as *const u8, __size: 6 },
            );
            let t_50: [u32; 6] = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_24).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_50 as *const u32, __size: 6 },
            );
            let v_25 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(25);
            let t_51: [u8; 7] = [0x80, 0xBF, 0x80, 0xBF, 0x80, 0xBF, 0xBF];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_25).bytes,
                initializer_list::<u8> { __begin: &raw const t_51 as *const u8, __size: 7 },
            );
            let t_52: [u32; 7] = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_25).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_52 as *const u32, __size: 7 },
            );
            let v_26 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(26);
            let t_53: [u8; 64] = [
                0x80, 0x81, 0x82, 0x83, 0x84, 0x85, 0x86, 0x87, 0x88, 0x89, 0x8A, 0x8B, 0x8C, 0x8D, 0x8E, 0x8F, 0x90,
                0x91, 0x92, 0x93, 0x94, 0x95, 0x96, 0x97, 0x98, 0x99, 0x9A, 0x9B, 0x9C, 0x9D, 0x9E, 0x9F, 0xA0, 0xA1,
                0xA2, 0xA3, 0xA4, 0xA5, 0xA6, 0xA7, 0xA8, 0xA9, 0xAA, 0xAB, 0xAC, 0xAD, 0xAE, 0xAF, 0xB0, 0xB1, 0xB2,
                0xB3, 0xB4, 0xB5, 0xB6, 0xB7, 0xB8, 0xB9, 0xBA, 0xBB, 0xBC, 0xBD, 0xBE, 0xBF,
            ];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_26).bytes,
                initializer_list::<u8> { __begin: &raw const t_53 as *const u8, __size: 64 },
            );
            let t_54: [u32; 64] = [
                0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD,
                0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD,
                0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD,
                0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD,
                0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD,
            ];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_26).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_54 as *const u32, __size: 64 },
            );
            let v_27 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(27);
            let t_55: [u8; 128] = [
                0xD0, 0x80, 0xD0, 0x81, 0xD0, 0x82, 0xD0, 0x83, 0xD0, 0x84, 0xD0, 0x85, 0xD0, 0x86, 0xD0, 0x87, 0xD0,
                0x88, 0xD0, 0x89, 0xD0, 0x8A, 0xD0, 0x8B, 0xD0, 0x8C, 0xD0, 0x8D, 0xD0, 0x8E, 0xD0, 0x8F, 0xD0, 0x90,
                0xD0, 0x91, 0xD0, 0x92, 0xD0, 0x93, 0xD0, 0x94, 0xD0, 0x95, 0xD0, 0x96, 0xD0, 0x97, 0xD0, 0x98, 0xD0,
                0x99, 0xD0, 0x9A, 0xD0, 0x9B, 0xD0, 0x9C, 0xD0, 0x9D, 0xD0, 0x9E, 0xD0, 0x9F, 0xD0, 0xA0, 0xD0, 0xA1,
                0xD0, 0xA2, 0xD0, 0xA3, 0xD0, 0xA4, 0xD0, 0xA5, 0xD0, 0xA6, 0xD0, 0xA7, 0xD0, 0xA8, 0xD0, 0xA9, 0xD0,
                0xAA, 0xD0, 0xAB, 0xD0, 0xAC, 0xD0, 0xAD, 0xD0, 0xAE, 0xD0, 0xAF, 0xD0, 0xB0, 0xD0, 0xB1, 0xD0, 0xB2,
                0xD0, 0xB3, 0xD0, 0xB4, 0xD0, 0xB5, 0xD0, 0xB6, 0xD0, 0xB7, 0xD0, 0xB8, 0xD0, 0xB9, 0xD0, 0xBA, 0xD0,
                0xBB, 0xD0, 0xBC, 0xD0, 0xBD, 0xD0, 0xBE, 0xD0, 0xBF,
            ];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_27).bytes,
                initializer_list::<u8> { __begin: &raw const t_55 as *const u8, __size: 128 },
            );
            let t_56: [u32; 64] = [
                0x400, 0x401, 0x402, 0x403, 0x404, 0x405, 0x406, 0x407, 0x408, 0x409, 0x40A, 0x40B, 0x40C, 0x40D,
                0x40E, 0x40F, 0x410, 0x411, 0x412, 0x413, 0x414, 0x415, 0x416, 0x417, 0x418, 0x419, 0x41A, 0x41B,
                0x41C, 0x41D, 0x41E, 0x41F, 0x420, 0x421, 0x422, 0x423, 0x424, 0x425, 0x426, 0x427, 0x428, 0x429,
                0x42A, 0x42B, 0x42C, 0x42D, 0x42E, 0x42F, 0x430, 0x431, 0x432, 0x433, 0x434, 0x435, 0x436, 0x437,
                0x438, 0x439, 0x43A, 0x43B, 0x43C, 0x43D, 0x43E, 0x43F,
            ];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_27).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_56 as *const u32, __size: 64 },
            );
            let v_28 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(28);
            let t_57: [u8; 64] = [
                0xC0, 0x20, 0xC1, 0x20, 0xC2, 0x20, 0xC3, 0x20, 0xC4, 0x20, 0xC5, 0x20, 0xC6, 0x20, 0xC7, 0x20, 0xC8,
                0x20, 0xC9, 0x20, 0xCA, 0x20, 0xCB, 0x20, 0xCC, 0x20, 0xCD, 0x20, 0xCE, 0x20, 0xCF, 0x20, 0xD0, 0x20,
                0xD1, 0x20, 0xD2, 0x20, 0xD3, 0x20, 0xD4, 0x20, 0xD5, 0x20, 0xD6, 0x20, 0xD7, 0x20, 0xD8, 0x20, 0xD9,
                0x20, 0xDA, 0x20, 0xDB, 0x20, 0xDC, 0x20, 0xDD, 0x20, 0xDE, 0x20, 0xDF, 0x20,
            ];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_28).bytes,
                initializer_list::<u8> { __begin: &raw const t_57 as *const u8, __size: 64 },
            );
            let t_58: [u32; 64] = [
                0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20,
                0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20,
                0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20,
                0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20,
                0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20,
            ];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_28).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_58 as *const u32, __size: 64 },
            );
            let v_29 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(29);
            let t_59: [u8; 32] = [
                0xE0, 0x20, 0xE1, 0x20, 0xE2, 0x20, 0xE3, 0x20, 0xE4, 0x20, 0xE5, 0x20, 0xE6, 0x20, 0xE7, 0x20, 0xE8,
                0x20, 0xE9, 0x20, 0xEA, 0x20, 0xEB, 0x20, 0xEC, 0x20, 0xED, 0x20, 0xEE, 0x20, 0xEF, 0x20,
            ];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_29).bytes,
                initializer_list::<u8> { __begin: &raw const t_59 as *const u8, __size: 32 },
            );
            let t_60: [u32; 32] = [
                0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20,
                0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20,
                0xFFFD, 0x20, 0xFFFD, 0x20,
            ];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_29).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_60 as *const u32, __size: 32 },
            );
            let v_30 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(30);
            let t_61: [u8; 16] =
                [0xF0, 0x20, 0xF1, 0x20, 0xF2, 0x20, 0xF3, 0x20, 0xF4, 0x20, 0xF5, 0x20, 0xF6, 0x20, 0xF7, 0x20];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_30).bytes,
                initializer_list::<u8> { __begin: &raw const t_61 as *const u8, __size: 16 },
            );
            let t_62: [u32; 16] = [
                0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20,
                0xFFFD, 0x20,
            ];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_30).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_62 as *const u32, __size: 16 },
            );
            let v_31 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(31);
            let t_63: [u8; 8] = [0xF8, 0x20, 0xF9, 0x20, 0xFA, 0x20, 0xFB, 0x20];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_31).bytes,
                initializer_list::<u8> { __begin: &raw const t_63 as *const u8, __size: 8 },
            );
            let t_64: [u32; 8] = [0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_31).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_64 as *const u32, __size: 8 },
            );
            let v_32 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(32);
            let t_65: [u8; 4] = [0xFC, 0x20, 0xFD, 0x20];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_32).bytes,
                initializer_list::<u8> { __begin: &raw const t_65 as *const u8, __size: 4 },
            );
            let t_66: [u32; 4] = [0xFFFD, 0x20, 0xFFFD, 0x20];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_32).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_66 as *const u32, __size: 4 },
            );
            let v_33 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(33);
            let t_67: [u8; 1] = [0xC0];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_33).bytes,
                initializer_list::<u8> { __begin: &raw const t_67 as *const u8, __size: 1 },
            );
            let t_68: [u32; 1] = [0xFFFD];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_33).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_68 as *const u32, __size: 1 },
            );
            let v_34 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(34);
            let t_69: [u8; 1] = [0xDF];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_34).bytes,
                initializer_list::<u8> { __begin: &raw const t_69 as *const u8, __size: 1 },
            );
            let t_70: [u32; 1] = [0xFFFD];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_34).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_70 as *const u32, __size: 1 },
            );
            let v_35 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(35);
            let t_71: [u8; 2] = [0xE8, 0x80];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_35).bytes,
                initializer_list::<u8> { __begin: &raw const t_71 as *const u8, __size: 2 },
            );
            let t_72: [u32; 1] = [0xFFFD];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_35).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_72 as *const u32, __size: 1 },
            );
            let v_36 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(36);
            let t_73: [u8; 2] = [0xE0, 0xBF];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_36).bytes,
                initializer_list::<u8> { __begin: &raw const t_73 as *const u8, __size: 2 },
            );
            let t_74: [u32; 1] = [0xFFFD];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_36).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_74 as *const u32, __size: 1 },
            );
            let v_37 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(37);
            let t_75: [u8; 2] = [0xEF, 0xBF];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_37).bytes,
                initializer_list::<u8> { __begin: &raw const t_75 as *const u8, __size: 2 },
            );
            let t_76: [u32; 1] = [0xFFFD];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_37).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_76 as *const u32, __size: 1 },
            );
            let v_38 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(38);
            let t_77: [u8; 2] = [0xE0, 0x80];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_38).bytes,
                initializer_list::<u8> { __begin: &raw const t_77 as *const u8, __size: 2 },
            );
            let t_78: [u32; 2] = [0xFFFD, 0xFFFD];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_38).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_78 as *const u32, __size: 2 },
            );
            let v_39 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(39);
            let t_79: [u8; 3] = [0xF1, 0x80, 0x80];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_39).bytes,
                initializer_list::<u8> { __begin: &raw const t_79 as *const u8, __size: 3 },
            );
            let t_80: [u32; 1] = [0xFFFD];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_39).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_80 as *const u32, __size: 1 },
            );
            let v_40 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(40);
            let t_81: [u8; 3] = [0xF4, 0x8F, 0xBF];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_40).bytes,
                initializer_list::<u8> { __begin: &raw const t_81 as *const u8, __size: 3 },
            );
            let t_82: [u32; 1] = [0xFFFD];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_40).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_82 as *const u32, __size: 1 },
            );
            let v_41 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(41);
            let t_83: [u8; 3] = [0xF0, 0x80, 0x80];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_41).bytes,
                initializer_list::<u8> { __begin: &raw const t_83 as *const u8, __size: 3 },
            );
            let t_84: [u32; 3] = [0xFFFD, 0xFFFD, 0xFFFD];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_41).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_84 as *const u32, __size: 3 },
            );
            let v_42 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(42);
            let t_85: [u8; 4] = [0xF8, 0x80, 0x80, 0x80];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_42).bytes,
                initializer_list::<u8> { __begin: &raw const t_85 as *const u8, __size: 4 },
            );
            let t_86: [u32; 4] = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_42).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_86 as *const u32, __size: 4 },
            );
            let v_43 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(43);
            let t_87: [u8; 4] = [0xFB, 0xBF, 0xBF, 0xBF];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_43).bytes,
                initializer_list::<u8> { __begin: &raw const t_87 as *const u8, __size: 4 },
            );
            let t_88: [u32; 4] = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_43).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_88 as *const u32, __size: 4 },
            );
            let v_44 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(44);
            let t_89: [u8; 5] = [0xFC, 0x80, 0x80, 0x80, 0x80];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_44).bytes,
                initializer_list::<u8> { __begin: &raw const t_89 as *const u8, __size: 5 },
            );
            let t_90: [u32; 5] = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_44).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_90 as *const u32, __size: 5 },
            );
            let v_45 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(45);
            let t_91: [u8; 5] = [0xFD, 0xBF, 0xBF, 0xBF, 0xBF];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_45).bytes,
                initializer_list::<u8> { __begin: &raw const t_91 as *const u8, __size: 5 },
            );
            let t_92: [u32; 5] = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_45).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_92 as *const u32, __size: 5 },
            );
            let v_46 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(46);
            let t_93: [u8; 37] = [
                0xC0, 0xDF, 0xE8, 0x80, 0xE0, 0xBF, 0xEF, 0xBF, 0xE0, 0x80, 0xF1, 0x80, 0x80, 0xF4, 0x8F, 0xBF, 0xF0,
                0x80, 0x80, 0xF8, 0x80, 0x80, 0x80, 0xFB, 0xBF, 0xBF, 0xBF, 0xFC, 0x80, 0x80, 0x80, 0x80, 0xFD, 0xBF,
                0xBF, 0xBF, 0xBF,
            ];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_46).bytes,
                initializer_list::<u8> { __begin: &raw const t_93 as *const u8, __size: 37 },
            );
            let t_94: [u32; 30] = [
                0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD,
                0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD,
                0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD,
            ];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_46).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_94 as *const u32, __size: 30 },
            );
            let v_47 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(47);
            let t_95: [u8; 2] = [0xC0, 0x20];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_47).bytes,
                initializer_list::<u8> { __begin: &raw const t_95 as *const u8, __size: 2 },
            );
            let t_96: [u32; 2] = [0xFFFD, 0x20];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_47).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_96 as *const u32, __size: 2 },
            );
            let v_48 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(48);
            let t_97: [u8; 2] = [0xDF, 0x20];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_48).bytes,
                initializer_list::<u8> { __begin: &raw const t_97 as *const u8, __size: 2 },
            );
            let t_98: [u32; 2] = [0xFFFD, 0x20];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_48).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_98 as *const u32, __size: 2 },
            );
            let v_49 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(49);
            let t_99: [u8; 3] = [0xE8, 0x80, 0x20];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_49).bytes,
                initializer_list::<u8> { __begin: &raw const t_99 as *const u8, __size: 3 },
            );
            let t_100: [u32; 2] = [0xFFFD, 0x20];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_49).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_100 as *const u32, __size: 2 },
            );
            let v_50 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(50);
            let t_101: [u8; 3] = [0xE0, 0xBF, 0x20];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_50).bytes,
                initializer_list::<u8> { __begin: &raw const t_101 as *const u8, __size: 3 },
            );
            let t_102: [u32; 2] = [0xFFFD, 0x20];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_50).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_102 as *const u32, __size: 2 },
            );
            let v_51 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(51);
            let t_103: [u8; 3] = [0xEF, 0xBF, 0x20];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_51).bytes,
                initializer_list::<u8> { __begin: &raw const t_103 as *const u8, __size: 3 },
            );
            let t_104: [u32; 2] = [0xFFFD, 0x20];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_51).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_104 as *const u32, __size: 2 },
            );
            let v_52 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(52);
            let t_105: [u8; 3] = [0xE0, 0x80, 0x20];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_52).bytes,
                initializer_list::<u8> { __begin: &raw const t_105 as *const u8, __size: 3 },
            );
            let t_106: [u32; 3] = [0xFFFD, 0xFFFD, 0x20];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_52).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_106 as *const u32, __size: 3 },
            );
            let v_53 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(53);
            let t_107: [u8; 4] = [0xF1, 0x80, 0x80, 0x20];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_53).bytes,
                initializer_list::<u8> { __begin: &raw const t_107 as *const u8, __size: 4 },
            );
            let t_108: [u32; 2] = [0xFFFD, 0x20];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_53).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_108 as *const u32, __size: 2 },
            );
            let v_54 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(54);
            let t_109: [u8; 4] = [0xF4, 0x8F, 0xBF, 0x20];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_54).bytes,
                initializer_list::<u8> { __begin: &raw const t_109 as *const u8, __size: 4 },
            );
            let t_110: [u32; 2] = [0xFFFD, 0x20];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_54).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_110 as *const u32, __size: 2 },
            );
            let v_55 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(55);
            let t_111: [u8; 4] = [0xF0, 0x80, 0x80, 0x20];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_55).bytes,
                initializer_list::<u8> { __begin: &raw const t_111 as *const u8, __size: 4 },
            );
            let t_112: [u32; 4] = [0xFFFD, 0xFFFD, 0xFFFD, 0x20];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_55).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_112 as *const u32, __size: 4 },
            );
            let v_56 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(56);
            let t_113: [u8; 5] = [0xF8, 0x80, 0x80, 0x80, 0x20];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_56).bytes,
                initializer_list::<u8> { __begin: &raw const t_113 as *const u8, __size: 5 },
            );
            let t_114: [u32; 5] = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0x20];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_56).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_114 as *const u32, __size: 5 },
            );
            let v_57 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(57);
            let t_115: [u8; 5] = [0xFB, 0xBF, 0xBF, 0xBF, 0x20];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_57).bytes,
                initializer_list::<u8> { __begin: &raw const t_115 as *const u8, __size: 5 },
            );
            let t_116: [u32; 5] = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0x20];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_57).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_116 as *const u32, __size: 5 },
            );
            let v_58 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(58);
            let t_117: [u8; 6] = [0xFC, 0x80, 0x80, 0x80, 0x80, 0x20];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_58).bytes,
                initializer_list::<u8> { __begin: &raw const t_117 as *const u8, __size: 6 },
            );
            let t_118: [u32; 6] = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0x20];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_58).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_118 as *const u32, __size: 6 },
            );
            let v_59 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(59);
            let t_119: [u8; 6] = [0xFD, 0xBF, 0xBF, 0xBF, 0xBF, 0x20];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_59).bytes,
                initializer_list::<u8> { __begin: &raw const t_119 as *const u8, __size: 6 },
            );
            let t_120: [u32; 6] = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0x20];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_59).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_120 as *const u32, __size: 6 },
            );
            let v_60 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(60);
            let t_121: [u8; 1] = [0xFE];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_60).bytes,
                initializer_list::<u8> { __begin: &raw const t_121 as *const u8, __size: 1 },
            );
            let t_122: [u32; 1] = [0xFFFD];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_60).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_122 as *const u32, __size: 1 },
            );
            let v_61 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(61);
            let t_123: [u8; 1] = [0xFF];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_61).bytes,
                initializer_list::<u8> { __begin: &raw const t_123 as *const u8, __size: 1 },
            );
            let t_124: [u32; 1] = [0xFFFD];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_61).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_124 as *const u32, __size: 1 },
            );
            let v_62 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(62);
            let t_125: [u8; 4] = [0xFE, 0xFE, 0xFF, 0xFF];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_62).bytes,
                initializer_list::<u8> { __begin: &raw const t_125 as *const u8, __size: 4 },
            );
            let t_126: [u32; 4] = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_62).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_126 as *const u32, __size: 4 },
            );
            let v_63 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(63);
            let t_127: [u8; 1] = [0xC0];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_63).bytes,
                initializer_list::<u8> { __begin: &raw const t_127 as *const u8, __size: 1 },
            );
            let t_128: [u32; 1] = [0xFFFD];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_63).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_128 as *const u32, __size: 1 },
            );
            let v_64 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(64);
            let t_129: [u8; 2] = [0xC0, 0xAA];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_64).bytes,
                initializer_list::<u8> { __begin: &raw const t_129 as *const u8, __size: 2 },
            );
            let t_130: [u32; 2] = [0xFFFD, 0xFFFD];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_64).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_130 as *const u32, __size: 2 },
            );
            let v_65 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(65);
            let t_131: [u8; 1] = [0xC1];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_65).bytes,
                initializer_list::<u8> { __begin: &raw const t_131 as *const u8, __size: 1 },
            );
            let t_132: [u32; 1] = [0xFFFD];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_65).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_132 as *const u32, __size: 1 },
            );
            let v_66 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(66);
            let t_133: [u8; 2] = [0xC1, 0xAA];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_66).bytes,
                initializer_list::<u8> { __begin: &raw const t_133 as *const u8, __size: 2 },
            );
            let t_134: [u32; 2] = [0xFFFD, 0xFFFD];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_66).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_134 as *const u32, __size: 2 },
            );
            let v_67 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(67);
            let t_135: [u8; 1] = [0xF5];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_67).bytes,
                initializer_list::<u8> { __begin: &raw const t_135 as *const u8, __size: 1 },
            );
            let t_136: [u32; 1] = [0xFFFD];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_67).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_136 as *const u32, __size: 1 },
            );
            let v_68 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(68);
            let t_137: [u8; 4] = [0xF5, 0xAA, 0xAA, 0xAA];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_68).bytes,
                initializer_list::<u8> { __begin: &raw const t_137 as *const u8, __size: 4 },
            );
            let t_138: [u32; 4] = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_68).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_138 as *const u32, __size: 4 },
            );
            let v_69 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(69);
            let t_139: [u8; 1] = [0xF6];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_69).bytes,
                initializer_list::<u8> { __begin: &raw const t_139 as *const u8, __size: 1 },
            );
            let t_140: [u32; 1] = [0xFFFD];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_69).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_140 as *const u32, __size: 1 },
            );
            let v_70 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(70);
            let t_141: [u8; 4] = [0xF6, 0xAA, 0xAA, 0xAA];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_70).bytes,
                initializer_list::<u8> { __begin: &raw const t_141 as *const u8, __size: 4 },
            );
            let t_142: [u32; 4] = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_70).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_142 as *const u32, __size: 4 },
            );
            let v_71 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(71);
            let t_143: [u8; 1] = [0xF7];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_71).bytes,
                initializer_list::<u8> { __begin: &raw const t_143 as *const u8, __size: 1 },
            );
            let t_144: [u32; 1] = [0xFFFD];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_71).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_144 as *const u32, __size: 1 },
            );
            let v_72 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(72);
            let t_145: [u8; 4] = [0xF7, 0xAA, 0xAA, 0xAA];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_72).bytes,
                initializer_list::<u8> { __begin: &raw const t_145 as *const u8, __size: 4 },
            );
            let t_146: [u32; 4] = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_72).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_146 as *const u32, __size: 4 },
            );
            let v_73 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(73);
            let t_147: [u8; 1] = [0xF8];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_73).bytes,
                initializer_list::<u8> { __begin: &raw const t_147 as *const u8, __size: 1 },
            );
            let t_148: [u32; 1] = [0xFFFD];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_73).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_148 as *const u32, __size: 1 },
            );
            let v_74 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(74);
            let t_149: [u8; 4] = [0xF8, 0xAA, 0xAA, 0xAA];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_74).bytes,
                initializer_list::<u8> { __begin: &raw const t_149 as *const u8, __size: 4 },
            );
            let t_150: [u32; 4] = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_74).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_150 as *const u32, __size: 4 },
            );
            let v_75 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(75);
            let t_151: [u8; 1] = [0xF9];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_75).bytes,
                initializer_list::<u8> { __begin: &raw const t_151 as *const u8, __size: 1 },
            );
            let t_152: [u32; 1] = [0xFFFD];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_75).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_152 as *const u32, __size: 1 },
            );
            let v_76 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(76);
            let t_153: [u8; 4] = [0xF9, 0xAA, 0xAA, 0xAA];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_76).bytes,
                initializer_list::<u8> { __begin: &raw const t_153 as *const u8, __size: 4 },
            );
            let t_154: [u32; 4] = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_76).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_154 as *const u32, __size: 4 },
            );
            let v_77 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(77);
            let t_155: [u8; 1] = [0xFA];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_77).bytes,
                initializer_list::<u8> { __begin: &raw const t_155 as *const u8, __size: 1 },
            );
            let t_156: [u32; 1] = [0xFFFD];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_77).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_156 as *const u32, __size: 1 },
            );
            let v_78 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(78);
            let t_157: [u8; 4] = [0xFA, 0xAA, 0xAA, 0xAA];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_78).bytes,
                initializer_list::<u8> { __begin: &raw const t_157 as *const u8, __size: 4 },
            );
            let t_158: [u32; 4] = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_78).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_158 as *const u32, __size: 4 },
            );
            let v_79 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(79);
            let t_159: [u8; 1] = [0xFB];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_79).bytes,
                initializer_list::<u8> { __begin: &raw const t_159 as *const u8, __size: 1 },
            );
            let t_160: [u32; 1] = [0xFFFD];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_79).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_160 as *const u32, __size: 1 },
            );
            let v_80 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(80);
            let t_161: [u8; 4] = [0xFB, 0xAA, 0xAA, 0xAA];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_80).bytes,
                initializer_list::<u8> { __begin: &raw const t_161 as *const u8, __size: 4 },
            );
            let t_162: [u32; 4] = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_80).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_162 as *const u32, __size: 4 },
            );
            let v_81 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(81);
            let t_163: [u8; 1] = [0xFC];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_81).bytes,
                initializer_list::<u8> { __begin: &raw const t_163 as *const u8, __size: 1 },
            );
            let t_164: [u32; 1] = [0xFFFD];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_81).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_164 as *const u32, __size: 1 },
            );
            let v_82 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(82);
            let t_165: [u8; 4] = [0xFC, 0xAA, 0xAA, 0xAA];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_82).bytes,
                initializer_list::<u8> { __begin: &raw const t_165 as *const u8, __size: 4 },
            );
            let t_166: [u32; 4] = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_82).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_166 as *const u32, __size: 4 },
            );
            let v_83 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(83);
            let t_167: [u8; 1] = [0xFD];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_83).bytes,
                initializer_list::<u8> { __begin: &raw const t_167 as *const u8, __size: 1 },
            );
            let t_168: [u32; 1] = [0xFFFD];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_83).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_168 as *const u32, __size: 1 },
            );
            let v_84 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(84);
            let t_169: [u8; 4] = [0xFD, 0xAA, 0xAA, 0xAA];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_84).bytes,
                initializer_list::<u8> { __begin: &raw const t_169 as *const u8, __size: 4 },
            );
            let t_170: [u32; 4] = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_84).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_170 as *const u32, __size: 4 },
            );
            let v_85 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(85);
            let t_171: [u8; 1] = [0xFE];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_85).bytes,
                initializer_list::<u8> { __begin: &raw const t_171 as *const u8, __size: 1 },
            );
            let t_172: [u32; 1] = [0xFFFD];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_85).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_172 as *const u32, __size: 1 },
            );
            let v_86 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(86);
            let t_173: [u8; 4] = [0xFE, 0xAA, 0xAA, 0xAA];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_86).bytes,
                initializer_list::<u8> { __begin: &raw const t_173 as *const u8, __size: 4 },
            );
            let t_174: [u32; 4] = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_86).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_174 as *const u32, __size: 4 },
            );
            let v_87 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(87);
            let t_175: [u8; 1] = [0xFF];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_87).bytes,
                initializer_list::<u8> { __begin: &raw const t_175 as *const u8, __size: 1 },
            );
            let t_176: [u32; 1] = [0xFFFD];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_87).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_176 as *const u32, __size: 1 },
            );
            let v_88 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(88);
            let t_177: [u8; 4] = [0xFF, 0xAA, 0xAA, 0xAA];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_88).bytes,
                initializer_list::<u8> { __begin: &raw const t_177 as *const u8, __size: 4 },
            );
            let t_178: [u32; 4] = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_88).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_178 as *const u32, __size: 4 },
            );
            let v_89 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(89);
            let t_179: [u8; 2] = [0xC0, 0xAF];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_89).bytes,
                initializer_list::<u8> { __begin: &raw const t_179 as *const u8, __size: 2 },
            );
            let t_180: [u32; 2] = [0xFFFD, 0xFFFD];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_89).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_180 as *const u32, __size: 2 },
            );
            let v_90 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(90);
            let t_181: [u8; 3] = [0xE0, 0x80, 0xAF];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_90).bytes,
                initializer_list::<u8> { __begin: &raw const t_181 as *const u8, __size: 3 },
            );
            let t_182: [u32; 3] = [0xFFFD, 0xFFFD, 0xFFFD];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_90).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_182 as *const u32, __size: 3 },
            );
            let v_91 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(91);
            let t_183: [u8; 4] = [0xF0, 0x80, 0x80, 0xAF];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_91).bytes,
                initializer_list::<u8> { __begin: &raw const t_183 as *const u8, __size: 4 },
            );
            let t_184: [u32; 4] = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_91).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_184 as *const u32, __size: 4 },
            );
            let v_92 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(92);
            let t_185: [u8; 5] = [0xF8, 0x80, 0x80, 0x80, 0xAF];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_92).bytes,
                initializer_list::<u8> { __begin: &raw const t_185 as *const u8, __size: 5 },
            );
            let t_186: [u32; 5] = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_92).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_186 as *const u32, __size: 5 },
            );
            let v_93 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(93);
            let t_187: [u8; 6] = [0xFC, 0x80, 0x80, 0x80, 0x80, 0xAF];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_93).bytes,
                initializer_list::<u8> { __begin: &raw const t_187 as *const u8, __size: 6 },
            );
            let t_188: [u32; 6] = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_93).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_188 as *const u32, __size: 6 },
            );
            let v_94 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(94);
            let t_189: [u8; 2] = [0xC1, 0xBF];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_94).bytes,
                initializer_list::<u8> { __begin: &raw const t_189 as *const u8, __size: 2 },
            );
            let t_190: [u32; 2] = [0xFFFD, 0xFFFD];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_94).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_190 as *const u32, __size: 2 },
            );
            let v_95 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(95);
            let t_191: [u8; 3] = [0xE0, 0x9F, 0xBF];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_95).bytes,
                initializer_list::<u8> { __begin: &raw const t_191 as *const u8, __size: 3 },
            );
            let t_192: [u32; 3] = [0xFFFD, 0xFFFD, 0xFFFD];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_95).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_192 as *const u32, __size: 3 },
            );
            let v_96 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(96);
            let t_193: [u8; 4] = [0xF0, 0x8F, 0xBF, 0xBF];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_96).bytes,
                initializer_list::<u8> { __begin: &raw const t_193 as *const u8, __size: 4 },
            );
            let t_194: [u32; 4] = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_96).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_194 as *const u32, __size: 4 },
            );
            let v_97 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(97);
            let t_195: [u8; 5] = [0xF8, 0x87, 0xBF, 0xBF, 0xBF];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_97).bytes,
                initializer_list::<u8> { __begin: &raw const t_195 as *const u8, __size: 5 },
            );
            let t_196: [u32; 5] = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_97).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_196 as *const u32, __size: 5 },
            );
            let v_98 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(98);
            let t_197: [u8; 6] = [0xFC, 0x83, 0xBF, 0xBF, 0xBF, 0xBF];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_98).bytes,
                initializer_list::<u8> { __begin: &raw const t_197 as *const u8, __size: 6 },
            );
            let t_198: [u32; 6] = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_98).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_198 as *const u32, __size: 6 },
            );
            let v_99 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(99);
            let t_199: [u8; 2] = [0xC0, 0x80];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_99).bytes,
                initializer_list::<u8> { __begin: &raw const t_199 as *const u8, __size: 2 },
            );
            let t_200: [u32; 2] = [0xFFFD, 0xFFFD];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_99).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_200 as *const u32, __size: 2 },
            );
            let v_100 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(100);
            let t_201: [u8; 3] = [0xE0, 0x80, 0x80];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_100).bytes,
                initializer_list::<u8> { __begin: &raw const t_201 as *const u8, __size: 3 },
            );
            let t_202: [u32; 3] = [0xFFFD, 0xFFFD, 0xFFFD];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_100).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_202 as *const u32, __size: 3 },
            );
            let v_101 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(101);
            let t_203: [u8; 4] = [0xF0, 0x80, 0x80, 0x80];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_101).bytes,
                initializer_list::<u8> { __begin: &raw const t_203 as *const u8, __size: 4 },
            );
            let t_204: [u32; 4] = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_101).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_204 as *const u32, __size: 4 },
            );
            let v_102 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(102);
            let t_205: [u8; 5] = [0xF8, 0x80, 0x80, 0x80, 0x80];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_102).bytes,
                initializer_list::<u8> { __begin: &raw const t_205 as *const u8, __size: 5 },
            );
            let t_206: [u32; 5] = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_102).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_206 as *const u32, __size: 5 },
            );
            let v_103 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(103);
            let t_207: [u8; 6] = [0xFC, 0x80, 0x80, 0x80, 0x80, 0x80];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_103).bytes,
                initializer_list::<u8> { __begin: &raw const t_207 as *const u8, __size: 6 },
            );
            let t_208: [u32; 6] = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_103).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_208 as *const u32, __size: 6 },
            );
            let v_104 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(104);
            let t_209: [u8; 3] = [0xED, 0xA0, 0x80];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_104).bytes,
                initializer_list::<u8> { __begin: &raw const t_209 as *const u8, __size: 3 },
            );
            let t_210: [u32; 3] = [0xFFFD, 0xFFFD, 0xFFFD];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_104).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_210 as *const u32, __size: 3 },
            );
            let v_105 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(105);
            let t_211: [u8; 3] = [0xED, 0xA0, 0x80];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_105).bytes,
                initializer_list::<u8> { __begin: &raw const t_211 as *const u8, __size: 3 },
            );
            let t_212: [u32; 3] = [0xFFFD, 0xFFFD, 0xFFFD];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_105).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_212 as *const u32, __size: 3 },
            );
            let v_106 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(106);
            let t_213: [u8; 3] = [0xED, 0xAD, 0xBF];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_106).bytes,
                initializer_list::<u8> { __begin: &raw const t_213 as *const u8, __size: 3 },
            );
            let t_214: [u32; 3] = [0xFFFD, 0xFFFD, 0xFFFD];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_106).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_214 as *const u32, __size: 3 },
            );
            let v_107 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(107);
            let t_215: [u8; 3] = [0xED, 0xAE, 0x80];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_107).bytes,
                initializer_list::<u8> { __begin: &raw const t_215 as *const u8, __size: 3 },
            );
            let t_216: [u32; 3] = [0xFFFD, 0xFFFD, 0xFFFD];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_107).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_216 as *const u32, __size: 3 },
            );
            let v_108 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(108);
            let t_217: [u8; 3] = [0xED, 0xAF, 0xBF];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_108).bytes,
                initializer_list::<u8> { __begin: &raw const t_217 as *const u8, __size: 3 },
            );
            let t_218: [u32; 3] = [0xFFFD, 0xFFFD, 0xFFFD];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_108).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_218 as *const u32, __size: 3 },
            );
            let v_109 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(109);
            let t_219: [u8; 3] = [0xED, 0xB0, 0x80];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_109).bytes,
                initializer_list::<u8> { __begin: &raw const t_219 as *const u8, __size: 3 },
            );
            let t_220: [u32; 3] = [0xFFFD, 0xFFFD, 0xFFFD];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_109).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_220 as *const u32, __size: 3 },
            );
            let v_110 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(110);
            let t_221: [u8; 3] = [0xED, 0xBE, 0x80];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_110).bytes,
                initializer_list::<u8> { __begin: &raw const t_221 as *const u8, __size: 3 },
            );
            let t_222: [u32; 3] = [0xFFFD, 0xFFFD, 0xFFFD];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_110).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_222 as *const u32, __size: 3 },
            );
            let v_111 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(111);
            let t_223: [u8; 3] = [0xED, 0xBF, 0xBF];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_111).bytes,
                initializer_list::<u8> { __begin: &raw const t_223 as *const u8, __size: 3 },
            );
            let t_224: [u32; 3] = [0xFFFD, 0xFFFD, 0xFFFD];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_111).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_224 as *const u32, __size: 3 },
            );
            let v_112 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(112);
            let t_225: [u8; 6] = [0xED, 0xA0, 0x80, 0xED, 0xB0, 0x80];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_112).bytes,
                initializer_list::<u8> { __begin: &raw const t_225 as *const u8, __size: 6 },
            );
            let t_226: [u32; 6] = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_112).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_226 as *const u32, __size: 6 },
            );
            let v_113 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(113);
            let t_227: [u8; 6] = [0xED, 0xA0, 0x80, 0xED, 0xBF, 0xBF];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_113).bytes,
                initializer_list::<u8> { __begin: &raw const t_227 as *const u8, __size: 6 },
            );
            let t_228: [u32; 6] = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_113).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_228 as *const u32, __size: 6 },
            );
            let v_114 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(114);
            let t_229: [u8; 6] = [0xED, 0xAD, 0xBF, 0xED, 0xB0, 0x80];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_114).bytes,
                initializer_list::<u8> { __begin: &raw const t_229 as *const u8, __size: 6 },
            );
            let t_230: [u32; 6] = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_114).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_230 as *const u32, __size: 6 },
            );
            let v_115 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(115);
            let t_231: [u8; 6] = [0xED, 0xAD, 0xBF, 0xED, 0xBF, 0xBF];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_115).bytes,
                initializer_list::<u8> { __begin: &raw const t_231 as *const u8, __size: 6 },
            );
            let t_232: [u32; 6] = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_115).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_232 as *const u32, __size: 6 },
            );
            let v_116 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(116);
            let t_233: [u8; 6] = [0xED, 0xAE, 0x80, 0xED, 0xB0, 0x80];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_116).bytes,
                initializer_list::<u8> { __begin: &raw const t_233 as *const u8, __size: 6 },
            );
            let t_234: [u32; 6] = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_116).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_234 as *const u32, __size: 6 },
            );
            let v_117 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(117);
            let t_235: [u8; 6] = [0xED, 0xAE, 0x80, 0xED, 0xBF, 0xBF];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_117).bytes,
                initializer_list::<u8> { __begin: &raw const t_235 as *const u8, __size: 6 },
            );
            let t_236: [u32; 6] = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_117).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_236 as *const u32, __size: 6 },
            );
            let v_118 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(118);
            let t_237: [u8; 6] = [0xED, 0xAF, 0xBF, 0xED, 0xB0, 0x80];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_118).bytes,
                initializer_list::<u8> { __begin: &raw const t_237 as *const u8, __size: 6 },
            );
            let t_238: [u32; 6] = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_118).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_238 as *const u32, __size: 6 },
            );
            let v_119 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(119);
            let t_239: [u8; 6] = [0xED, 0xAF, 0xBF, 0xED, 0xBF, 0xBF];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_119).bytes,
                initializer_list::<u8> { __begin: &raw const t_239 as *const u8, __size: 6 },
            );
            let t_240: [u32; 6] = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_119).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_240 as *const u32, __size: 6 },
            );
            let v_120 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(120);
            let t_241: [u8; 2] = [0xED, 0xA0];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_120).bytes,
                initializer_list::<u8> { __begin: &raw const t_241 as *const u8, __size: 2 },
            );
            let t_242: [u32; 2] = [0xFFFD, 0xFFFD];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_120).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_242 as *const u32, __size: 2 },
            );
            let v_121 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(121);
            let t_243: [u8; 2] = [0xED, 0xA0];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_121).bytes,
                initializer_list::<u8> { __begin: &raw const t_243 as *const u8, __size: 2 },
            );
            let t_244: [u32; 2] = [0xFFFD, 0xFFFD];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_121).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_244 as *const u32, __size: 2 },
            );
            let v_122 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(122);
            let t_245: [u8; 2] = [0xED, 0xAD];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_122).bytes,
                initializer_list::<u8> { __begin: &raw const t_245 as *const u8, __size: 2 },
            );
            let t_246: [u32; 2] = [0xFFFD, 0xFFFD];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_122).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_246 as *const u32, __size: 2 },
            );
            let v_123 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(123);
            let t_247: [u8; 2] = [0xED, 0xAE];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_123).bytes,
                initializer_list::<u8> { __begin: &raw const t_247 as *const u8, __size: 2 },
            );
            let t_248: [u32; 2] = [0xFFFD, 0xFFFD];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_123).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_248 as *const u32, __size: 2 },
            );
            let v_124 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(124);
            let t_249: [u8; 2] = [0xED, 0xAF];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_124).bytes,
                initializer_list::<u8> { __begin: &raw const t_249 as *const u8, __size: 2 },
            );
            let t_250: [u32; 2] = [0xFFFD, 0xFFFD];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_124).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_250 as *const u32, __size: 2 },
            );
            let v_125 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(125);
            let t_251: [u8; 2] = [0xED, 0xB0];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_125).bytes,
                initializer_list::<u8> { __begin: &raw const t_251 as *const u8, __size: 2 },
            );
            let t_252: [u32; 2] = [0xFFFD, 0xFFFD];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_125).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_252 as *const u32, __size: 2 },
            );
            let v_126 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(126);
            let t_253: [u8; 2] = [0xED, 0xBE];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_126).bytes,
                initializer_list::<u8> { __begin: &raw const t_253 as *const u8, __size: 2 },
            );
            let t_254: [u32; 2] = [0xFFFD, 0xFFFD];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_126).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_254 as *const u32, __size: 2 },
            );
            let v_127 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(127);
            let t_255: [u8; 2] = [0xED, 0xBF];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_127).bytes,
                initializer_list::<u8> { __begin: &raw const t_255 as *const u8, __size: 2 },
            );
            let t_256: [u32; 2] = [0xFFFD, 0xFFFD];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_127).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_256 as *const u32, __size: 2 },
            );
            let v_128 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(128);
            let t_257: [u8; 3] = [0xEF, 0xBF, 0xBE];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_128).bytes,
                initializer_list::<u8> { __begin: &raw const t_257 as *const u8, __size: 3 },
            );
            let t_258: [u32; 1] = [0xFFFE];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_128).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_258 as *const u32, __size: 1 },
            );
            let v_129 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(129);
            let t_259: [u8; 3] = [0xEF, 0xBF, 0xBF];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_129).bytes,
                initializer_list::<u8> { __begin: &raw const t_259 as *const u8, __size: 3 },
            );
            let t_260: [u32; 1] = [0xFFFF];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_129).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_260 as *const u32, __size: 1 },
            );
            let v_130 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(130);
            let t_261: [u8; 96] = [
                0xEF, 0xB7, 0x90, 0xEF, 0xB7, 0x91, 0xEF, 0xB7, 0x92, 0xEF, 0xB7, 0x93, 0xEF, 0xB7, 0x94, 0xEF, 0xB7,
                0x95, 0xEF, 0xB7, 0x96, 0xEF, 0xB7, 0x97, 0xEF, 0xB7, 0x98, 0xEF, 0xB7, 0x99, 0xEF, 0xB7, 0x9A, 0xEF,
                0xB7, 0x9B, 0xEF, 0xB7, 0x9C, 0xEF, 0xB7, 0x9D, 0xEF, 0xB7, 0x9E, 0xEF, 0xB7, 0x9F, 0xEF, 0xB7, 0xA0,
                0xEF, 0xB7, 0xA1, 0xEF, 0xB7, 0xA2, 0xEF, 0xB7, 0xA3, 0xEF, 0xB7, 0xA4, 0xEF, 0xB7, 0xA5, 0xEF, 0xB7,
                0xA6, 0xEF, 0xB7, 0xA7, 0xEF, 0xB7, 0xA8, 0xEF, 0xB7, 0xA9, 0xEF, 0xB7, 0xAA, 0xEF, 0xB7, 0xAB, 0xEF,
                0xB7, 0xAC, 0xEF, 0xB7, 0xAD, 0xEF, 0xB7, 0xAE, 0xEF, 0xB7, 0xAF,
            ];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_130).bytes,
                initializer_list::<u8> { __begin: &raw const t_261 as *const u8, __size: 96 },
            );
            let t_262: [u32; 32] = [
                0xFDD0, 0xFDD1, 0xFDD2, 0xFDD3, 0xFDD4, 0xFDD5, 0xFDD6, 0xFDD7, 0xFDD8, 0xFDD9, 0xFDDA, 0xFDDB, 0xFDDC,
                0xFDDD, 0xFDDE, 0xFDDF, 0xFDE0, 0xFDE1, 0xFDE2, 0xFDE3, 0xFDE4, 0xFDE5, 0xFDE6, 0xFDE7, 0xFDE8, 0xFDE9,
                0xFDEA, 0xFDEB, 0xFDEC, 0xFDED, 0xFDEE, 0xFDEF,
            ];
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_130).unicode_expected,
                initializer_list::<u32> { __begin: &raw const t_262 as *const u32, __size: 32 },
            );
            let v_131 = (data
                as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(131);
            let t_263: [u8; 64] = [
                0xF0, 0x9F, 0xBF, 0xBE, 0xF0, 0x9F, 0xBF, 0xBF, 0xF0, 0xAF, 0xBF, 0xBE, 0xF0, 0xAF, 0xBF, 0xBF, 0xF0,
                0xBF, 0xBF, 0xBE, 0xF0, 0xBF, 0xBF, 0xBF, 0xF1, 0x8F, 0xBF, 0xBE, 0xF1, 0x8F, 0xBF, 0xBF, 0xF1, 0x9F,
                0xBF, 0xBE, 0xF1, 0x9F, 0xBF, 0xBF, 0xF1, 0xAF, 0xBF, 0xBE, 0xF1, 0xAF, 0xBF, 0xBF, 0xF1, 0xBF, 0xBF,
                0xBE, 0xF1, 0xBF, 0xBF, 0xBF, 0xF2, 0x8F, 0xBF, 0xBE, 0xF2, 0x8F, 0xBF, 0xBF,
            ];
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*v_131).bytes,
                initializer_list::<u8> { __begin: &raw const t_263 as *const u8, __size: 64 },
            );
            VectorU32Allocator::construct_from_initializer_list(
                &raw mut (*v_131).unicode_expected,
                initializer_list::<u32> {
                    __begin: &[
                        0x1FFFEu32, 0x1FFFF, 0x2FFFE, 0x2FFFF, 0x3FFFE, 0x3FFFF, 0x4FFFE, 0x4FFFF, 0x5FFFE, 0x5FFFF,
                        0x6FFFE, 0x6FFFF, 0x7FFFE, 0x7FFFF, 0x8FFFE, 0x8FFFF,
                    ] as *const [u32; 16] as *const u32,
                    __size: 16,
                },
            );
        }
        let _data = rt::guard(data);
        for at_1 in rt::each_in(data) {
            rt::object!(
                test =
                    UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase::construct_copy(
                        at_1
                    )
            );
            // For figuring out which test fails:
            rt::fprintf(*stderr.p(), c"test: ".as_ptr(), rt::va!());
            for b in rt::values(
                VectorWasmType::begin(&raw mut (*test).bytes).__i,
                VectorWasmType::end(&raw mut (*test).bytes).__i,
            ) {
                rt::fprintf(*stderr.p(), c"%x ".as_ptr(), rt::va!(b as i32));
            }
            rt::fprintf(*stderr.p(), c"\n".as_ptr(), rt::va!());
            rt::scoped!(VectorU32Allocator, output_normal = VectorU32Allocator::new());
            decode_normally(&raw const (*test).bytes, &raw mut output_normal);
            check_eq_3!(
                VectorU32Allocator::size(&raw const output_normal),
                VectorU32Allocator::size(&raw const (*test).unicode_expected),
                c"output_normal.size() == test.unicode_expected.size()"
            );
            for i in 0..VectorU32Allocator::size(&raw const output_normal) {
                check_eq_2!(
                    *VectorU32Allocator::index(&raw mut output_normal, i),
                    *VectorU32Allocator::index(&raw mut (*test).unicode_expected, i),
                    c"output_normal[i] == test.unicode_expected[i]"
                );
            }
            rt::scoped!(VectorU32Allocator, output_incremental = VectorU32Allocator::new());
            decode_incrementally(&raw const (*test).bytes, &raw mut output_incremental);
            check_eq_3!(
                VectorU32Allocator::size(&raw const output_incremental),
                VectorU32Allocator::size(&raw const (*test).unicode_expected),
                c"output_incremental.size() == test.unicode_expected.size()"
            );
            for i in 0..VectorU32Allocator::size(&raw const output_incremental) {
                check_eq_2!(
                    *VectorU32Allocator::index(&raw mut output_incremental, i),
                    *VectorU32Allocator::index(&raw mut (*test).unicode_expected, i),
                    c"output_incremental[i] == test.unicode_expected[i]"
                );
            }
            rt::scoped!(VectorU32Allocator, output_utf16 = VectorU32Allocator::new());
            decode_utf16(&raw const (*test).bytes, &raw mut output_utf16);
            check_eq_3!(
                VectorU32Allocator::size(&raw const output_utf16),
                VectorU32Allocator::size(&raw const (*test).unicode_expected),
                c"output_utf16.size() == test.unicode_expected.size()"
            );
            for i in 0..VectorU32Allocator::size(&raw const output_utf16) {
                check_eq_2!(
                    *VectorU32Allocator::index(&raw mut output_utf16, i),
                    *VectorU32Allocator::index(&raw mut (*test).unicode_expected, i),
                    c"output_utf16[i] == test.unicode_expected[i]"
                );
            }
        }
    }
}

pub static UNICODE_TEST_INCREMENTAL_UTF8_DECODING_VS_NON_INCREMENTAL_UTF8_DECODING_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_unicode_test_incremental_utf8_decoding_vs_non_incremental_utf8_decoding_test_test_info() {
    *UNICODE_TEST_INCREMENTAL_UTF8_DECODING_VS_NON_INCREMENTAL_UTF8_DECODING_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrUnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"UnicodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/strings/unicode-unittest.cc".as_ptr(),
                113,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/strings/unicode-unittest.cc".as_ptr(),
                113,
            ),
            UniquePtrUnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTest>>(TestFactoryImplVtable::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTest>::new_unicode_test_incremental_utf8_decoding_vs_non_incremental_utf8_decoding_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

/// Unfortunately, V8 has two UTF-8 decoders. This test checks that they
/// produce the same result. This test was inspired by
/// https://www.cl.cam.ac.uk/~mgk25/ucs/examples/UTF-8-test.txt .
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
    pub bytes: VectorWasmType,
    pub unicode_expected: VectorU32Allocator,
}

impl UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        VectorWasmType::construct_copy_vector(&raw mut (*this).bytes, &raw const (*p1).bytes);
        VectorU32Allocator::construct_copy(&raw mut (*this).unicode_expected, &raw const (*p1).unicode_expected);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorU32Allocator::destroy(&raw mut (*this).unicode_expected);
        VectorWasmType::destroy(&raw mut (*this).bytes);
    }
}

impl rt::Destroy for UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase) {
        UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase::destroy(this)
    }
}

impl UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const UNICODE_TEST_INCREMENTAL_UTF8_DECODING_VS_NON_INCREMENTAL_UTF8_DECODING_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestVtable {
    pub destroy: unsafe fn(*mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTest),
    pub delete: unsafe fn(*mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTest),
    pub set_up: unsafe fn(*mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTest),
    pub tear_down: unsafe fn(*mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTest),
    pub test_body: unsafe fn(*mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTest),
    pub setup: unsafe fn(
        *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static UNICODE_TEST_INCREMENTAL_UTF8_DECODING_VS_NON_INCREMENTAL_UTF8_DECODING_TEST_VTABLE: rt::Const<(
    rt::VTable<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestVtable {
        destroy: UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTest::destroy,
        delete: |p0| unsafe {
            UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
