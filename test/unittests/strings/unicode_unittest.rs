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
use crate::lib::string::string;
use crate::lib::vector::vector;
use crate::src::base::logging::{check_eq_2, check_eq_3, cmp_eq_impl_i32_lhs, v8_fatal};
use crate::src::base::vector::{ConstVector, vector_of_2};
use crate::src::strings::unicode::{Utf16, Utf8};
use crate::src::strings::unicode_decoder::{DecoderTraitsUtf8Decoder, Utf8Decoder, Utf8DecoderBase};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{get_test_type_id, make_and_register_test_info};
use crate::third_party::utf8_decoder::utf8_decoder::Utf8DfaDecoder;

pub unsafe fn decode_normally(bytes: *const vector<u8, allocator<u8>>, output: *mut vector<u32, allocator<u32>>) {
    let mut cursor: usize = 0;
    while cursor < vector::<u8, allocator<u8>>::size(bytes) {
        vector::<u32, allocator<u32>>::push_back_move(
            output,
            Utf8::value_of(
                vector::<u8, allocator<u8>>::data(bytes).add(cursor),
                vector::<u8, allocator<u8>>::size(bytes),
                &raw mut cursor,
            ),
        );
    }
}

pub unsafe fn decode_utf16(bytes: *const vector<u8, allocator<u8>>, output: *mut vector<u32, allocator<u32>>) {
    let utf8_data =
        vector_of_2::<*const vector<u8, allocator<u8>>, ConstVector<u8>, *const u8, vector<u8, allocator<u8>>>(bytes);
    rt::local!(decoder = Utf8Decoder::construct(utf8_data));
    rt::scoped!(vector<u16, allocator<u16>>, utf16 = vector::<u16, allocator<u16>>::with_n((*decoder).base.utf16_length() as usize));
    Utf8DecoderBase::<Utf8Decoder>::decode_u16::<
        { Utf8DfaDecoder::ACCEPT },
        Utf8DfaDecoder,
        { DecoderTraitsUtf8Decoder::ALLOW_INCOMPLETE_SEQUENCES },
    >(
        decoder as *mut Utf8DecoderBase<Utf8Decoder>, vector::<u16, allocator<u16>>::data_mut(&raw mut utf16), utf8_data
    );
    // Decode back into code points
    let mut i: usize = 0;
    while i < vector::<u16, allocator<u16>>::size(&raw const utf16) {
        let b = *vector::<u16, allocator<u16>>::index_mut(&raw mut utf16, i);
        if Utf16::is_lead_surrogate(b as i32) {
            i += 1;
            vector::<u32, allocator<u32>>::push_back_move(
                output,
                Utf16::combine_surrogate_pair(
                    b as u32,
                    *vector::<u16, allocator<u16>>::index_mut(&raw mut utf16, i) as u32,
                ) as u32,
            );
        } else {
            vector::<u32, allocator<u32>>::push_back_move(output, b as u32);
        }
        i = i.wrapping_add(1);
    }
}

pub unsafe fn decode_incrementally(bytes: *const vector<u8, allocator<u8>>, output: *mut vector<u32, allocator<u32>>) {
    let mut buffer: u32 = 0;
    let mut state = Utf8DfaDecoder::ACCEPT;
    let mut cursor = vector::<u8, allocator<u8>>::data(bytes);
    let end = vector::<u8, allocator<u8>>::data(bytes).add(vector::<u8, allocator<u8>>::size(bytes));
    while cursor < end {
        let result = Utf8::value_of_incremental(&raw mut cursor, &raw mut state, &raw mut buffer);
        if result != Utf8::INCOMPLETE {
            vector::<u32, allocator<u32>>::push_back_copy(output, result);
        }
    }
    let result = Utf8::value_of_incremental_finish(&raw mut state);
    if result != Utf8::BUFFER_EMPTY {
        vector::<u32, allocator<u32>>::push_back_copy(output, result);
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
            let mut t = rt::room!([u32; 1]);
            let mut t_2 = rt::room!([u32; 1]);
            let mut t_4 = rt::room!([u32; 1]);
            let mut t_6 = rt::room!([u32; 1]);
            let mut t_8 = rt::room!([u32; 1]);
            let mut t_10 = rt::room!([u32; 1]);
            let t_12: [u8; 1] = [0];
            *(data as *mut UnicodeTestUtf16BufferReuseTestTestBodyTestCase) =
                UnicodeTestUtf16BufferReuseTestTestBodyTestCase {
                    bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(
                        initializer_list::<u8>::of(&raw const t_12),
                    ),
                    unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(
                        initializer_list::<u32>::of({
                            t = [0];
                            &raw const t
                        }),
                    ),
                };
            let t_3: [u8; 2] = [0xC2, 0x80];
            *(data as *mut UnicodeTestUtf16BufferReuseTestTestBodyTestCase).add(1) =
                UnicodeTestUtf16BufferReuseTestTestBodyTestCase {
                    bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(
                        initializer_list::<u8>::of(&raw const t_3),
                    ),
                    unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(
                        initializer_list::<u32>::of({
                            t_2 = [0x80];
                            &raw const t_2
                        }),
                    ),
                };
            let t_5: [u8; 3] = [0xE0, 0xA0, 0x80];
            *(data as *mut UnicodeTestUtf16BufferReuseTestTestBodyTestCase).add(2) =
                UnicodeTestUtf16BufferReuseTestTestBodyTestCase {
                    bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(
                        initializer_list::<u8>::of(&raw const t_5),
                    ),
                    unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(
                        initializer_list::<u32>::of({
                            t_4 = [0x800];
                            &raw const t_4
                        }),
                    ),
                };
            let t_7: [u8; 4] = [0xF0, 0x90, 0x80, 0x80];
            *(data as *mut UnicodeTestUtf16BufferReuseTestTestBodyTestCase).add(3) =
                UnicodeTestUtf16BufferReuseTestTestBodyTestCase {
                    bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(
                        initializer_list::<u8>::of(&raw const t_7),
                    ),
                    unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(
                        initializer_list::<u32>::of({
                            t_6 = [0x10000];
                            &raw const t_6
                        }),
                    ),
                };
            let t_9: [u8; 3] = [0xE0, 0xA0, 0x80];
            *(data as *mut UnicodeTestUtf16BufferReuseTestTestBodyTestCase).add(4) =
                UnicodeTestUtf16BufferReuseTestTestBodyTestCase {
                    bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(
                        initializer_list::<u8>::of(&raw const t_9),
                    ),
                    unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(
                        initializer_list::<u32>::of({
                            t_8 = [0x800];
                            &raw const t_8
                        }),
                    ),
                };
            let t_11: [u8; 2] = [0xC2, 0x80];
            *(data as *mut UnicodeTestUtf16BufferReuseTestTestBodyTestCase).add(5) =
                UnicodeTestUtf16BufferReuseTestTestBodyTestCase {
                    bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(
                        initializer_list::<u8>::of(&raw const t_11),
                    ),
                    unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(
                        initializer_list::<u32>::of({
                            t_10 = [0x80];
                            &raw const t_10
                        }),
                    ),
                };
            *(data as *mut UnicodeTestUtf16BufferReuseTestTestBodyTestCase).add(6) =
                UnicodeTestUtf16BufferReuseTestTestBodyTestCase {
                    bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(
                        initializer_list::<u8>::of(&[0]),
                    ),
                    unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(
                        initializer_list::<u32>::of(&[0]),
                    ),
                };
        }
        let _data = rt::guard(data);
        for at_1 in rt::each_in(data) {
            rt::scoped!(
                UnicodeTestUtf16BufferReuseTestTestBodyTestCase,
                test = UnicodeTestUtf16BufferReuseTestTestBodyTestCase::new_copy(at_1)
            );
            // For figuring out which test fails:
            rt::fprintf(*stderr.p(), c"test: ".as_ptr(), rt::va!());
            for b in rt::values(
                vector::<u8, allocator<u8>>::begin_mut(&raw mut test.bytes).__i,
                vector::<u8, allocator<u8>>::end_mut(&raw mut test.bytes).__i,
            ) {
                rt::fprintf(*stderr.p(), c"%x ".as_ptr(), rt::va!(b as i32));
            }
            rt::fprintf(*stderr.p(), c"\n".as_ptr(), rt::va!());
            rt::scoped!(vector<u32, allocator<u32>>, output_utf16 = vector::<u32, allocator<u32>>::new());
            decode_utf16(&raw const test.bytes, &raw mut output_utf16);
            check_eq_3!(
                vector::<u32, allocator<u32>>::size(&raw const output_utf16),
                vector::<u32, allocator<u32>>::size(&raw const test.unicode_expected),
                c"output_utf16.size() == test.unicode_expected.size()"
            );
            for i in 0..vector::<u32, allocator<u32>>::size(&raw const output_utf16) {
                check_eq_2!(
                    *vector::<u32, allocator<u32>>::index_mut(&raw mut output_utf16, i),
                    *vector::<u32, allocator<u32>>::index_mut(&raw mut test.unicode_expected, i),
                    c"output_utf16[i] == test.unicode_expected[i]"
                );
            }
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"UnicodeTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"Utf16BufferReuse".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/strings/unicode-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                70,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/strings/unicode-unittest.cc".as_ptr(),
                70,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/strings/unicode-unittest.cc".as_ptr(),
                70,
            ),
            UniquePtrUnicodeTestUtf16BufferReuseTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<UnicodeTestUtf16BufferReuseTest>,
                    UniquePtrUnicodeTestUtf16BufferReuseTest,
                >(
                    TestFactoryImpl::<UnicodeTestUtf16BufferReuseTest>::new_unicode_test_utf16_buffer_reuse_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

/// Not enough continuation bytes before string ends.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnicodeTestUtf16BufferReuseTestTestBodyTestCase {
    pub bytes: vector<u8, allocator<u8>>,
    pub unicode_expected: vector<u32, allocator<u32>>,
}

impl UnicodeTestUtf16BufferReuseTestTestBodyTestCase {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self {
            bytes: vector::<u8, allocator<u8>>::new_copy_vector(&raw const (*other).bytes),
            unicode_expected: vector::<u32, allocator<u32>>::new_copy(&raw const (*other).unicode_expected),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<u32, allocator<u32>>::destroy(&raw mut (*this).unicode_expected);
        vector::<u8, allocator<u8>>::destroy(&raw mut (*this).bytes);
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
        (*this).base.vptr = rt::table!(UNICODE_TEST_UTF16_BUFFER_REUSE_TEST_VTABLE);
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
        rt::scoped!(vector<u32, allocator<u32>>, output_utf16 = vector::<u32, allocator<u32>>::new());
        // Not enough continuation bytes before string ends.
        decode_utf16(
            &rt::scoped(vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(
                initializer_list::<u8>::of(&[0, 0xF0, 0x90, 0x80, 0x80, 0]),
            ))
            .0,
            &raw mut output_utf16,
        );
        let _cmp = cmp_eq_impl_i32_lhs::<u32>(*vector::<u32, allocator<u32>>::index_mut(&raw mut output_utf16, 0), 0);
        rt::check!(_cmp, v8_fatal, c"output_utf16[0] == 0x00");
        let _cmp =
            cmp_eq_impl_i32_lhs::<u32>(*vector::<u32, allocator<u32>>::index_mut(&raw mut output_utf16, 1), 0x10000);
        rt::check!(_cmp, v8_fatal, c"output_utf16[1] == 0x10000");
        let _cmp = cmp_eq_impl_i32_lhs::<u32>(*vector::<u32, allocator<u32>>::index_mut(&raw mut output_utf16, 0), 0);
        rt::check!(_cmp, v8_fatal, c"output_utf16[0] == 0x00");
    }
}

pub static UNICODE_TEST_SURROGATE_OVERRUNS_BUFFER_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_unicode_test_surrogate_overruns_buffer_test_test_info() {
    *UNICODE_TEST_SURROGATE_OVERRUNS_BUFFER_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"UnicodeTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SurrogateOverrunsBuffer".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/strings/unicode-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 104)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/strings/unicode-unittest.cc".as_ptr(), 104), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/strings/unicode-unittest.cc".as_ptr(), 104), UniquePtrUnicodeTestSurrogateOverrunsBufferTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<UnicodeTestSurrogateOverrunsBufferTest>, UniquePtrUnicodeTestSurrogateOverrunsBufferTest>(TestFactoryImpl::<UnicodeTestSurrogateOverrunsBufferTest>::new_unicode_test_surrogate_overruns_buffer_test())).0) as *mut TestFactoryBase)
    };
}

impl UnicodeTestSurrogateOverrunsBufferTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(UNICODE_TEST_SURROGATE_OVERRUNS_BUFFER_TEST_VTABLE);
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
            let mut t = rt::room!([u32; 5]);
            let mut t_2 = rt::room!([u32; 1]);
            let mut t_4 = rt::room!([u32; 1]);
            let mut t_6 = rt::room!([u32; 1]);
            let mut t_8 = rt::room!([u32; 1]);
            let mut t_10 = rt::room!([u32; 5]);
            let mut t_12 = rt::room!([u32; 6]);
            let mut t_14 = rt::room!([u32; 1]);
            let mut t_16 = rt::room!([u32; 1]);
            let mut t_18 = rt::room!([u32; 1]);
            let mut t_20 = rt::room!([u32; 4]);
            let mut t_22 = rt::room!([u32; 5]);
            let mut t_24 = rt::room!([u32; 6]);
            let mut t_26 = rt::room!([u32; 1]);
            let mut t_28 = rt::room!([u32; 1]);
            let mut t_30 = rt::room!([u32; 1]);
            let mut t_32 = rt::room!([u32; 1]);
            let mut t_34 = rt::room!([u32; 4]);
            let mut t_36 = rt::room!([u32; 1]);
            let mut t_38 = rt::room!([u32; 1]);
            let mut t_40 = rt::room!([u32; 2]);
            let mut t_42 = rt::room!([u32; 3]);
            let mut t_44 = rt::room!([u32; 4]);
            let mut t_46 = rt::room!([u32; 5]);
            let mut t_48 = rt::room!([u32; 6]);
            let mut t_50 = rt::room!([u32; 7]);
            let mut t_52 = rt::room!([u32; 64]);
            let mut t_54 = rt::room!([u32; 64]);
            let mut t_56 = rt::room!([u32; 64]);
            let mut t_58 = rt::room!([u32; 32]);
            let mut t_60 = rt::room!([u32; 16]);
            let mut t_62 = rt::room!([u32; 8]);
            let mut t_64 = rt::room!([u32; 4]);
            let mut t_66 = rt::room!([u32; 1]);
            let mut t_68 = rt::room!([u32; 1]);
            let mut t_70 = rt::room!([u32; 1]);
            let mut t_72 = rt::room!([u32; 1]);
            let mut t_74 = rt::room!([u32; 1]);
            let mut t_76 = rt::room!([u32; 2]);
            let mut t_78 = rt::room!([u32; 1]);
            let mut t_80 = rt::room!([u32; 1]);
            let mut t_82 = rt::room!([u32; 3]);
            let mut t_84 = rt::room!([u32; 4]);
            let mut t_86 = rt::room!([u32; 4]);
            let mut t_88 = rt::room!([u32; 5]);
            let mut t_90 = rt::room!([u32; 5]);
            let mut t_92 = rt::room!([u32; 30]);
            let mut t_94 = rt::room!([u32; 2]);
            let mut t_96 = rt::room!([u32; 2]);
            let mut t_98 = rt::room!([u32; 2]);
            let mut t_100 = rt::room!([u32; 2]);
            let mut t_102 = rt::room!([u32; 2]);
            let mut t_104 = rt::room!([u32; 3]);
            let mut t_106 = rt::room!([u32; 2]);
            let mut t_108 = rt::room!([u32; 2]);
            let mut t_110 = rt::room!([u32; 4]);
            let mut t_112 = rt::room!([u32; 5]);
            let mut t_114 = rt::room!([u32; 5]);
            let mut t_116 = rt::room!([u32; 6]);
            let mut t_118 = rt::room!([u32; 6]);
            let mut t_120 = rt::room!([u32; 1]);
            let mut t_122 = rt::room!([u32; 1]);
            let mut t_124 = rt::room!([u32; 4]);
            let mut t_126 = rt::room!([u32; 1]);
            let mut t_128 = rt::room!([u32; 2]);
            let mut t_130 = rt::room!([u32; 1]);
            let mut t_132 = rt::room!([u32; 2]);
            let mut t_134 = rt::room!([u32; 1]);
            let mut t_136 = rt::room!([u32; 4]);
            let mut t_138 = rt::room!([u32; 1]);
            let mut t_140 = rt::room!([u32; 4]);
            let mut t_142 = rt::room!([u32; 1]);
            let mut t_144 = rt::room!([u32; 4]);
            let mut t_146 = rt::room!([u32; 1]);
            let mut t_148 = rt::room!([u32; 4]);
            let mut t_150 = rt::room!([u32; 1]);
            let mut t_152 = rt::room!([u32; 4]);
            let mut t_154 = rt::room!([u32; 1]);
            let mut t_156 = rt::room!([u32; 4]);
            let mut t_158 = rt::room!([u32; 1]);
            let mut t_160 = rt::room!([u32; 4]);
            let mut t_162 = rt::room!([u32; 1]);
            let mut t_164 = rt::room!([u32; 4]);
            let mut t_166 = rt::room!([u32; 1]);
            let mut t_168 = rt::room!([u32; 4]);
            let mut t_170 = rt::room!([u32; 1]);
            let mut t_172 = rt::room!([u32; 4]);
            let mut t_174 = rt::room!([u32; 1]);
            let mut t_176 = rt::room!([u32; 4]);
            let mut t_178 = rt::room!([u32; 2]);
            let mut t_180 = rt::room!([u32; 3]);
            let mut t_182 = rt::room!([u32; 4]);
            let mut t_184 = rt::room!([u32; 5]);
            let mut t_186 = rt::room!([u32; 6]);
            let mut t_188 = rt::room!([u32; 2]);
            let mut t_190 = rt::room!([u32; 3]);
            let mut t_192 = rt::room!([u32; 4]);
            let mut t_194 = rt::room!([u32; 5]);
            let mut t_196 = rt::room!([u32; 6]);
            let mut t_198 = rt::room!([u32; 2]);
            let mut t_200 = rt::room!([u32; 3]);
            let mut t_202 = rt::room!([u32; 4]);
            let mut t_204 = rt::room!([u32; 5]);
            let mut t_206 = rt::room!([u32; 6]);
            let mut t_208 = rt::room!([u32; 3]);
            let mut t_210 = rt::room!([u32; 3]);
            let mut t_212 = rt::room!([u32; 3]);
            let mut t_214 = rt::room!([u32; 3]);
            let mut t_216 = rt::room!([u32; 3]);
            let mut t_218 = rt::room!([u32; 3]);
            let mut t_220 = rt::room!([u32; 3]);
            let mut t_222 = rt::room!([u32; 3]);
            let mut t_224 = rt::room!([u32; 6]);
            let mut t_226 = rt::room!([u32; 6]);
            let mut t_228 = rt::room!([u32; 6]);
            let mut t_230 = rt::room!([u32; 6]);
            let mut t_232 = rt::room!([u32; 6]);
            let mut t_234 = rt::room!([u32; 6]);
            let mut t_236 = rt::room!([u32; 6]);
            let mut t_238 = rt::room!([u32; 6]);
            let mut t_240 = rt::room!([u32; 2]);
            let mut t_242 = rt::room!([u32; 2]);
            let mut t_244 = rt::room!([u32; 2]);
            let mut t_246 = rt::room!([u32; 2]);
            let mut t_248 = rt::room!([u32; 2]);
            let mut t_250 = rt::room!([u32; 2]);
            let mut t_252 = rt::room!([u32; 2]);
            let mut t_254 = rt::room!([u32; 2]);
            let mut t_256 = rt::room!([u32; 1]);
            let mut t_258 = rt::room!([u32; 1]);
            let mut t_260 = rt::room!([u32; 32]);
            let t_262: [u8; 11] = [0xCE, 0xBA, 0xE1, 0xBD, 0xB9, 0xCF, 0x83, 0xCE, 0xBC, 0xCE, 0xB5];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase) =
                UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                    bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(
                        initializer_list::<u8>::of(&raw const t_262),
                    ),
                    unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(
                        initializer_list::<u32>::of({
                            t = [0x3BA, 0x1F79, 0x3C3, 0x3BC, 0x3B5];
                            &raw const t
                        }),
                    ),
                };
            let t_3: [u8; 1] = [0];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase).add(1) =
                UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                    bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(
                        initializer_list::<u8>::of(&raw const t_3),
                    ),
                    unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(
                        initializer_list::<u32>::of({
                            t_2 = [0];
                            &raw const t_2
                        }),
                    ),
                };
            let t_5: [u8; 2] = [0xC2, 0x80];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase).add(2) =
                UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                    bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(
                        initializer_list::<u8>::of(&raw const t_5),
                    ),
                    unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(
                        initializer_list::<u32>::of({
                            t_4 = [0x80];
                            &raw const t_4
                        }),
                    ),
                };
            let t_7: [u8; 3] = [0xE0, 0xA0, 0x80];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase).add(3) =
                UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                    bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(
                        initializer_list::<u8>::of(&raw const t_7),
                    ),
                    unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(
                        initializer_list::<u32>::of({
                            t_6 = [0x800];
                            &raw const t_6
                        }),
                    ),
                };
            let t_9: [u8; 4] = [0xF0, 0x90, 0x80, 0x80];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase).add(4) =
                UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                    bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(
                        initializer_list::<u8>::of(&raw const t_9),
                    ),
                    unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(
                        initializer_list::<u32>::of({
                            t_8 = [0x10000];
                            &raw const t_8
                        }),
                    ),
                };
            let t_11: [u8; 5] = [0xF8, 0x88, 0x80, 0x80, 0x80];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase).add(5) =
                UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                    bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(
                        initializer_list::<u8>::of(&raw const t_11),
                    ),
                    unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(
                        initializer_list::<u32>::of({
                            t_10 = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
                            &raw const t_10
                        }),
                    ),
                };
            let t_13: [u8; 6] = [0xFC, 0x84, 0x80, 0x80, 0x80, 0x80];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase).add(6) =
                UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                    bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(
                        initializer_list::<u8>::of(&raw const t_13),
                    ),
                    unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(
                        initializer_list::<u32>::of({
                            t_12 = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
                            &raw const t_12
                        }),
                    ),
                };
            let t_15: [u8; 1] = [0x7F];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase).add(7) =
                UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                    bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(
                        initializer_list::<u8>::of(&raw const t_15),
                    ),
                    unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(
                        initializer_list::<u32>::of({
                            t_14 = [0x7F];
                            &raw const t_14
                        }),
                    ),
                };
            let t_17: [u8; 2] = [0xDF, 0xBF];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase).add(8) =
                UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                    bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(
                        initializer_list::<u8>::of(&raw const t_17),
                    ),
                    unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(
                        initializer_list::<u32>::of({
                            t_16 = [0x7FF];
                            &raw const t_16
                        }),
                    ),
                };
            let t_19: [u8; 3] = [0xEF, 0xBF, 0xBF];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase).add(9) =
                UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                    bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(
                        initializer_list::<u8>::of(&raw const t_19),
                    ),
                    unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(
                        initializer_list::<u32>::of({
                            t_18 = [0xFFFF];
                            &raw const t_18
                        }),
                    ),
                };
            let t_21: [u8; 4] = [0xF7, 0xBF, 0xBF, 0xBF];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(10) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_21,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_20 = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
                    &raw const t_20
                })),
            };
            let t_23: [u8; 5] = [0xFB, 0xBF, 0xBF, 0xBF, 0xBF];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(11) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_23,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_22 = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
                    &raw const t_22
                })),
            };
            let t_25: [u8; 6] = [0xFD, 0xBF, 0xBF, 0xBF, 0xBF, 0xBF];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(12) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_25,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_24 = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
                    &raw const t_24
                })),
            };
            let t_27: [u8; 3] = [0xED, 0x9F, 0xBF];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(13) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_27,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_26 = [0xD7FF];
                    &raw const t_26
                })),
            };
            let t_29: [u8; 3] = [0xEE, 0x80, 0x80];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(14) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_29,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_28 = [0xE000];
                    &raw const t_28
                })),
            };
            let t_31: [u8; 3] = [0xEF, 0xBF, 0xBD];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(15) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_31,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_30 = [0xFFFD];
                    &raw const t_30
                })),
            };
            let t_33: [u8; 4] = [0xF4, 0x8F, 0xBF, 0xBF];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(16) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_33,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_32 = [0x10FFFF];
                    &raw const t_32
                })),
            };
            let t_35: [u8; 4] = [0xF4, 0x90, 0x80, 0x80];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(17) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_35,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_34 = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
                    &raw const t_34
                })),
            };
            let t_37: [u8; 1] = [0x80];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(18) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_37,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_36 = [0xFFFD];
                    &raw const t_36
                })),
            };
            let t_39: [u8; 1] = [0xBF];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(19) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_39,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_38 = [0xFFFD];
                    &raw const t_38
                })),
            };
            let t_41: [u8; 2] = [0x80, 0xBF];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(20) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_41,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_40 = [0xFFFD, 0xFFFD];
                    &raw const t_40
                })),
            };
            let t_43: [u8; 3] = [0x80, 0xBF, 0x80];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(21) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_43,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_42 = [0xFFFD, 0xFFFD, 0xFFFD];
                    &raw const t_42
                })),
            };
            let t_45: [u8; 4] = [0x80, 0xBF, 0x80, 0xBF];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(22) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_45,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_44 = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
                    &raw const t_44
                })),
            };
            let t_47: [u8; 5] = [0x80, 0xBF, 0x80, 0xBF, 0x80];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(23) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_47,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_46 = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
                    &raw const t_46
                })),
            };
            let t_49: [u8; 6] = [0x80, 0xBF, 0x80, 0xBF, 0x80, 0xBF];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(24) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_49,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_48 = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
                    &raw const t_48
                })),
            };
            let t_51: [u8; 7] = [0x80, 0xBF, 0x80, 0xBF, 0x80, 0xBF, 0xBF];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(25) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_51,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_50 = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
                    &raw const t_50
                })),
            };
            let t_53: [u8; 64] = [
                0x80, 0x81, 0x82, 0x83, 0x84, 0x85, 0x86, 0x87, 0x88, 0x89, 0x8A, 0x8B, 0x8C, 0x8D, 0x8E, 0x8F, 0x90,
                0x91, 0x92, 0x93, 0x94, 0x95, 0x96, 0x97, 0x98, 0x99, 0x9A, 0x9B, 0x9C, 0x9D, 0x9E, 0x9F, 0xA0, 0xA1,
                0xA2, 0xA3, 0xA4, 0xA5, 0xA6, 0xA7, 0xA8, 0xA9, 0xAA, 0xAB, 0xAC, 0xAD, 0xAE, 0xAF, 0xB0, 0xB1, 0xB2,
                0xB3, 0xB4, 0xB5, 0xB6, 0xB7, 0xB8, 0xB9, 0xBA, 0xBB, 0xBC, 0xBD, 0xBE, 0xBF,
            ];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(26) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_53,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_52 = [
                        0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD,
                        0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD,
                        0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD,
                        0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD,
                        0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD,
                        0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD,
                    ];
                    &raw const t_52
                })),
            };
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
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(27) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_55,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_54 = [
                        0x400, 0x401, 0x402, 0x403, 0x404, 0x405, 0x406, 0x407, 0x408, 0x409, 0x40A, 0x40B, 0x40C,
                        0x40D, 0x40E, 0x40F, 0x410, 0x411, 0x412, 0x413, 0x414, 0x415, 0x416, 0x417, 0x418, 0x419,
                        0x41A, 0x41B, 0x41C, 0x41D, 0x41E, 0x41F, 0x420, 0x421, 0x422, 0x423, 0x424, 0x425, 0x426,
                        0x427, 0x428, 0x429, 0x42A, 0x42B, 0x42C, 0x42D, 0x42E, 0x42F, 0x430, 0x431, 0x432, 0x433,
                        0x434, 0x435, 0x436, 0x437, 0x438, 0x439, 0x43A, 0x43B, 0x43C, 0x43D, 0x43E, 0x43F,
                    ];
                    &raw const t_54
                })),
            };
            let t_57: [u8; 64] = [
                0xC0, 0x20, 0xC1, 0x20, 0xC2, 0x20, 0xC3, 0x20, 0xC4, 0x20, 0xC5, 0x20, 0xC6, 0x20, 0xC7, 0x20, 0xC8,
                0x20, 0xC9, 0x20, 0xCA, 0x20, 0xCB, 0x20, 0xCC, 0x20, 0xCD, 0x20, 0xCE, 0x20, 0xCF, 0x20, 0xD0, 0x20,
                0xD1, 0x20, 0xD2, 0x20, 0xD3, 0x20, 0xD4, 0x20, 0xD5, 0x20, 0xD6, 0x20, 0xD7, 0x20, 0xD8, 0x20, 0xD9,
                0x20, 0xDA, 0x20, 0xDB, 0x20, 0xDC, 0x20, 0xDD, 0x20, 0xDE, 0x20, 0xDF, 0x20,
            ];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(28) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_57,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_56 = [
                        0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD,
                        0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20,
                        0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD,
                        0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20,
                        0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20,
                    ];
                    &raw const t_56
                })),
            };
            let t_59: [u8; 32] = [
                0xE0, 0x20, 0xE1, 0x20, 0xE2, 0x20, 0xE3, 0x20, 0xE4, 0x20, 0xE5, 0x20, 0xE6, 0x20, 0xE7, 0x20, 0xE8,
                0x20, 0xE9, 0x20, 0xEA, 0x20, 0xEB, 0x20, 0xEC, 0x20, 0xED, 0x20, 0xEE, 0x20, 0xEF, 0x20,
            ];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(29) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_59,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_58 = [
                        0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD,
                        0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20,
                        0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20,
                    ];
                    &raw const t_58
                })),
            };
            let t_61: [u8; 16] =
                [0xF0, 0x20, 0xF1, 0x20, 0xF2, 0x20, 0xF3, 0x20, 0xF4, 0x20, 0xF5, 0x20, 0xF6, 0x20, 0xF7, 0x20];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(30) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_61,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_60 = [
                        0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD,
                        0x20, 0xFFFD, 0x20,
                    ];
                    &raw const t_60
                })),
            };
            let t_63: [u8; 8] = [0xF8, 0x20, 0xF9, 0x20, 0xFA, 0x20, 0xFB, 0x20];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(31) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_63,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_62 = [0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20];
                    &raw const t_62
                })),
            };
            let t_65: [u8; 4] = [0xFC, 0x20, 0xFD, 0x20];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(32) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_65,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_64 = [0xFFFD, 0x20, 0xFFFD, 0x20];
                    &raw const t_64
                })),
            };
            let t_67: [u8; 1] = [0xC0];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(33) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_67,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_66 = [0xFFFD];
                    &raw const t_66
                })),
            };
            let t_69: [u8; 1] = [0xDF];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(34) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_69,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_68 = [0xFFFD];
                    &raw const t_68
                })),
            };
            let t_71: [u8; 2] = [0xE8, 0x80];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(35) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_71,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_70 = [0xFFFD];
                    &raw const t_70
                })),
            };
            let t_73: [u8; 2] = [0xE0, 0xBF];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(36) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_73,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_72 = [0xFFFD];
                    &raw const t_72
                })),
            };
            let t_75: [u8; 2] = [0xEF, 0xBF];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(37) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_75,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_74 = [0xFFFD];
                    &raw const t_74
                })),
            };
            let t_77: [u8; 2] = [0xE0, 0x80];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(38) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_77,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_76 = [0xFFFD, 0xFFFD];
                    &raw const t_76
                })),
            };
            let t_79: [u8; 3] = [0xF1, 0x80, 0x80];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(39) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_79,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_78 = [0xFFFD];
                    &raw const t_78
                })),
            };
            let t_81: [u8; 3] = [0xF4, 0x8F, 0xBF];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(40) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_81,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_80 = [0xFFFD];
                    &raw const t_80
                })),
            };
            let t_83: [u8; 3] = [0xF0, 0x80, 0x80];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(41) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_83,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_82 = [0xFFFD, 0xFFFD, 0xFFFD];
                    &raw const t_82
                })),
            };
            let t_85: [u8; 4] = [0xF8, 0x80, 0x80, 0x80];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(42) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_85,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_84 = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
                    &raw const t_84
                })),
            };
            let t_87: [u8; 4] = [0xFB, 0xBF, 0xBF, 0xBF];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(43) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_87,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_86 = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
                    &raw const t_86
                })),
            };
            let t_89: [u8; 5] = [0xFC, 0x80, 0x80, 0x80, 0x80];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(44) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_89,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_88 = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
                    &raw const t_88
                })),
            };
            let t_91: [u8; 5] = [0xFD, 0xBF, 0xBF, 0xBF, 0xBF];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(45) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_91,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_90 = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
                    &raw const t_90
                })),
            };
            let t_93: [u8; 37] = [
                0xC0, 0xDF, 0xE8, 0x80, 0xE0, 0xBF, 0xEF, 0xBF, 0xE0, 0x80, 0xF1, 0x80, 0x80, 0xF4, 0x8F, 0xBF, 0xF0,
                0x80, 0x80, 0xF8, 0x80, 0x80, 0x80, 0xFB, 0xBF, 0xBF, 0xBF, 0xFC, 0x80, 0x80, 0x80, 0x80, 0xFD, 0xBF,
                0xBF, 0xBF, 0xBF,
            ];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(46) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_93,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_92 = [
                        0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD,
                        0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD,
                        0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD,
                    ];
                    &raw const t_92
                })),
            };
            let t_95: [u8; 2] = [0xC0, 0x20];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(47) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_95,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_94 = [0xFFFD, 0x20];
                    &raw const t_94
                })),
            };
            let t_97: [u8; 2] = [0xDF, 0x20];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(48) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_97,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_96 = [0xFFFD, 0x20];
                    &raw const t_96
                })),
            };
            let t_99: [u8; 3] = [0xE8, 0x80, 0x20];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(49) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_99,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_98 = [0xFFFD, 0x20];
                    &raw const t_98
                })),
            };
            let t_101: [u8; 3] = [0xE0, 0xBF, 0x20];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(50) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_101,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_100 = [0xFFFD, 0x20];
                    &raw const t_100
                })),
            };
            let t_103: [u8; 3] = [0xEF, 0xBF, 0x20];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(51) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_103,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_102 = [0xFFFD, 0x20];
                    &raw const t_102
                })),
            };
            let t_105: [u8; 3] = [0xE0, 0x80, 0x20];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(52) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_105,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_104 = [0xFFFD, 0xFFFD, 0x20];
                    &raw const t_104
                })),
            };
            let t_107: [u8; 4] = [0xF1, 0x80, 0x80, 0x20];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(53) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_107,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_106 = [0xFFFD, 0x20];
                    &raw const t_106
                })),
            };
            let t_109: [u8; 4] = [0xF4, 0x8F, 0xBF, 0x20];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(54) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_109,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_108 = [0xFFFD, 0x20];
                    &raw const t_108
                })),
            };
            let t_111: [u8; 4] = [0xF0, 0x80, 0x80, 0x20];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(55) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_111,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_110 = [0xFFFD, 0xFFFD, 0xFFFD, 0x20];
                    &raw const t_110
                })),
            };
            let t_113: [u8; 5] = [0xF8, 0x80, 0x80, 0x80, 0x20];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(56) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_113,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_112 = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0x20];
                    &raw const t_112
                })),
            };
            let t_115: [u8; 5] = [0xFB, 0xBF, 0xBF, 0xBF, 0x20];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(57) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_115,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_114 = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0x20];
                    &raw const t_114
                })),
            };
            let t_117: [u8; 6] = [0xFC, 0x80, 0x80, 0x80, 0x80, 0x20];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(58) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_117,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_116 = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0x20];
                    &raw const t_116
                })),
            };
            let t_119: [u8; 6] = [0xFD, 0xBF, 0xBF, 0xBF, 0xBF, 0x20];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(59) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_119,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_118 = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0x20];
                    &raw const t_118
                })),
            };
            let t_121: [u8; 1] = [0xFE];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(60) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_121,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_120 = [0xFFFD];
                    &raw const t_120
                })),
            };
            let t_123: [u8; 1] = [0xFF];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(61) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_123,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_122 = [0xFFFD];
                    &raw const t_122
                })),
            };
            let t_125: [u8; 4] = [0xFE, 0xFE, 0xFF, 0xFF];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(62) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_125,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_124 = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
                    &raw const t_124
                })),
            };
            let t_127: [u8; 1] = [0xC0];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(63) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_127,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_126 = [0xFFFD];
                    &raw const t_126
                })),
            };
            let t_129: [u8; 2] = [0xC0, 0xAA];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(64) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_129,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_128 = [0xFFFD, 0xFFFD];
                    &raw const t_128
                })),
            };
            let t_131: [u8; 1] = [0xC1];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(65) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_131,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_130 = [0xFFFD];
                    &raw const t_130
                })),
            };
            let t_133: [u8; 2] = [0xC1, 0xAA];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(66) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_133,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_132 = [0xFFFD, 0xFFFD];
                    &raw const t_132
                })),
            };
            let t_135: [u8; 1] = [0xF5];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(67) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_135,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_134 = [0xFFFD];
                    &raw const t_134
                })),
            };
            let t_137: [u8; 4] = [0xF5, 0xAA, 0xAA, 0xAA];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(68) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_137,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_136 = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
                    &raw const t_136
                })),
            };
            let t_139: [u8; 1] = [0xF6];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(69) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_139,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_138 = [0xFFFD];
                    &raw const t_138
                })),
            };
            let t_141: [u8; 4] = [0xF6, 0xAA, 0xAA, 0xAA];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(70) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_141,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_140 = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
                    &raw const t_140
                })),
            };
            let t_143: [u8; 1] = [0xF7];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(71) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_143,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_142 = [0xFFFD];
                    &raw const t_142
                })),
            };
            let t_145: [u8; 4] = [0xF7, 0xAA, 0xAA, 0xAA];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(72) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_145,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_144 = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
                    &raw const t_144
                })),
            };
            let t_147: [u8; 1] = [0xF8];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(73) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_147,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_146 = [0xFFFD];
                    &raw const t_146
                })),
            };
            let t_149: [u8; 4] = [0xF8, 0xAA, 0xAA, 0xAA];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(74) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_149,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_148 = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
                    &raw const t_148
                })),
            };
            let t_151: [u8; 1] = [0xF9];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(75) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_151,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_150 = [0xFFFD];
                    &raw const t_150
                })),
            };
            let t_153: [u8; 4] = [0xF9, 0xAA, 0xAA, 0xAA];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(76) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_153,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_152 = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
                    &raw const t_152
                })),
            };
            let t_155: [u8; 1] = [0xFA];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(77) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_155,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_154 = [0xFFFD];
                    &raw const t_154
                })),
            };
            let t_157: [u8; 4] = [0xFA, 0xAA, 0xAA, 0xAA];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(78) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_157,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_156 = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
                    &raw const t_156
                })),
            };
            let t_159: [u8; 1] = [0xFB];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(79) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_159,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_158 = [0xFFFD];
                    &raw const t_158
                })),
            };
            let t_161: [u8; 4] = [0xFB, 0xAA, 0xAA, 0xAA];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(80) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_161,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_160 = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
                    &raw const t_160
                })),
            };
            let t_163: [u8; 1] = [0xFC];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(81) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_163,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_162 = [0xFFFD];
                    &raw const t_162
                })),
            };
            let t_165: [u8; 4] = [0xFC, 0xAA, 0xAA, 0xAA];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(82) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_165,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_164 = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
                    &raw const t_164
                })),
            };
            let t_167: [u8; 1] = [0xFD];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(83) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_167,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_166 = [0xFFFD];
                    &raw const t_166
                })),
            };
            let t_169: [u8; 4] = [0xFD, 0xAA, 0xAA, 0xAA];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(84) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_169,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_168 = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
                    &raw const t_168
                })),
            };
            let t_171: [u8; 1] = [0xFE];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(85) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_171,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_170 = [0xFFFD];
                    &raw const t_170
                })),
            };
            let t_173: [u8; 4] = [0xFE, 0xAA, 0xAA, 0xAA];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(86) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_173,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_172 = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
                    &raw const t_172
                })),
            };
            let t_175: [u8; 1] = [0xFF];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(87) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_175,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_174 = [0xFFFD];
                    &raw const t_174
                })),
            };
            let t_177: [u8; 4] = [0xFF, 0xAA, 0xAA, 0xAA];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(88) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_177,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_176 = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
                    &raw const t_176
                })),
            };
            let t_179: [u8; 2] = [0xC0, 0xAF];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(89) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_179,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_178 = [0xFFFD, 0xFFFD];
                    &raw const t_178
                })),
            };
            let t_181: [u8; 3] = [0xE0, 0x80, 0xAF];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(90) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_181,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_180 = [0xFFFD, 0xFFFD, 0xFFFD];
                    &raw const t_180
                })),
            };
            let t_183: [u8; 4] = [0xF0, 0x80, 0x80, 0xAF];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(91) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_183,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_182 = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
                    &raw const t_182
                })),
            };
            let t_185: [u8; 5] = [0xF8, 0x80, 0x80, 0x80, 0xAF];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(92) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_185,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_184 = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
                    &raw const t_184
                })),
            };
            let t_187: [u8; 6] = [0xFC, 0x80, 0x80, 0x80, 0x80, 0xAF];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(93) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_187,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_186 = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
                    &raw const t_186
                })),
            };
            let t_189: [u8; 2] = [0xC1, 0xBF];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(94) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_189,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_188 = [0xFFFD, 0xFFFD];
                    &raw const t_188
                })),
            };
            let t_191: [u8; 3] = [0xE0, 0x9F, 0xBF];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(95) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_191,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_190 = [0xFFFD, 0xFFFD, 0xFFFD];
                    &raw const t_190
                })),
            };
            let t_193: [u8; 4] = [0xF0, 0x8F, 0xBF, 0xBF];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(96) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_193,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_192 = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
                    &raw const t_192
                })),
            };
            let t_195: [u8; 5] = [0xF8, 0x87, 0xBF, 0xBF, 0xBF];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(97) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_195,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_194 = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
                    &raw const t_194
                })),
            };
            let t_197: [u8; 6] = [0xFC, 0x83, 0xBF, 0xBF, 0xBF, 0xBF];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(98) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_197,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_196 = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
                    &raw const t_196
                })),
            };
            let t_199: [u8; 2] = [0xC0, 0x80];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(99) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_199,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_198 = [0xFFFD, 0xFFFD];
                    &raw const t_198
                })),
            };
            let t_201: [u8; 3] = [0xE0, 0x80, 0x80];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(100) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_201,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_200 = [0xFFFD, 0xFFFD, 0xFFFD];
                    &raw const t_200
                })),
            };
            let t_203: [u8; 4] = [0xF0, 0x80, 0x80, 0x80];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(101) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_203,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_202 = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
                    &raw const t_202
                })),
            };
            let t_205: [u8; 5] = [0xF8, 0x80, 0x80, 0x80, 0x80];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(102) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_205,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_204 = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
                    &raw const t_204
                })),
            };
            let t_207: [u8; 6] = [0xFC, 0x80, 0x80, 0x80, 0x80, 0x80];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(103) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_207,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_206 = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
                    &raw const t_206
                })),
            };
            let t_209: [u8; 3] = [0xED, 0xA0, 0x80];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(104) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_209,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_208 = [0xFFFD, 0xFFFD, 0xFFFD];
                    &raw const t_208
                })),
            };
            let t_211: [u8; 3] = [0xED, 0xA0, 0x80];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(105) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_211,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_210 = [0xFFFD, 0xFFFD, 0xFFFD];
                    &raw const t_210
                })),
            };
            let t_213: [u8; 3] = [0xED, 0xAD, 0xBF];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(106) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_213,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_212 = [0xFFFD, 0xFFFD, 0xFFFD];
                    &raw const t_212
                })),
            };
            let t_215: [u8; 3] = [0xED, 0xAE, 0x80];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(107) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_215,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_214 = [0xFFFD, 0xFFFD, 0xFFFD];
                    &raw const t_214
                })),
            };
            let t_217: [u8; 3] = [0xED, 0xAF, 0xBF];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(108) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_217,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_216 = [0xFFFD, 0xFFFD, 0xFFFD];
                    &raw const t_216
                })),
            };
            let t_219: [u8; 3] = [0xED, 0xB0, 0x80];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(109) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_219,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_218 = [0xFFFD, 0xFFFD, 0xFFFD];
                    &raw const t_218
                })),
            };
            let t_221: [u8; 3] = [0xED, 0xBE, 0x80];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(110) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_221,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_220 = [0xFFFD, 0xFFFD, 0xFFFD];
                    &raw const t_220
                })),
            };
            let t_223: [u8; 3] = [0xED, 0xBF, 0xBF];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(111) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_223,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_222 = [0xFFFD, 0xFFFD, 0xFFFD];
                    &raw const t_222
                })),
            };
            let t_225: [u8; 6] = [0xED, 0xA0, 0x80, 0xED, 0xB0, 0x80];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(112) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_225,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_224 = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
                    &raw const t_224
                })),
            };
            let t_227: [u8; 6] = [0xED, 0xA0, 0x80, 0xED, 0xBF, 0xBF];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(113) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_227,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_226 = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
                    &raw const t_226
                })),
            };
            let t_229: [u8; 6] = [0xED, 0xAD, 0xBF, 0xED, 0xB0, 0x80];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(114) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_229,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_228 = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
                    &raw const t_228
                })),
            };
            let t_231: [u8; 6] = [0xED, 0xAD, 0xBF, 0xED, 0xBF, 0xBF];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(115) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_231,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_230 = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
                    &raw const t_230
                })),
            };
            let t_233: [u8; 6] = [0xED, 0xAE, 0x80, 0xED, 0xB0, 0x80];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(116) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_233,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_232 = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
                    &raw const t_232
                })),
            };
            let t_235: [u8; 6] = [0xED, 0xAE, 0x80, 0xED, 0xBF, 0xBF];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(117) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_235,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_234 = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
                    &raw const t_234
                })),
            };
            let t_237: [u8; 6] = [0xED, 0xAF, 0xBF, 0xED, 0xB0, 0x80];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(118) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_237,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_236 = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
                    &raw const t_236
                })),
            };
            let t_239: [u8; 6] = [0xED, 0xAF, 0xBF, 0xED, 0xBF, 0xBF];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(119) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_239,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_238 = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
                    &raw const t_238
                })),
            };
            let t_241: [u8; 2] = [0xED, 0xA0];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(120) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_241,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_240 = [0xFFFD, 0xFFFD];
                    &raw const t_240
                })),
            };
            let t_243: [u8; 2] = [0xED, 0xA0];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(121) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_243,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_242 = [0xFFFD, 0xFFFD];
                    &raw const t_242
                })),
            };
            let t_245: [u8; 2] = [0xED, 0xAD];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(122) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_245,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_244 = [0xFFFD, 0xFFFD];
                    &raw const t_244
                })),
            };
            let t_247: [u8; 2] = [0xED, 0xAE];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(123) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_247,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_246 = [0xFFFD, 0xFFFD];
                    &raw const t_246
                })),
            };
            let t_249: [u8; 2] = [0xED, 0xAF];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(124) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_249,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_248 = [0xFFFD, 0xFFFD];
                    &raw const t_248
                })),
            };
            let t_251: [u8; 2] = [0xED, 0xB0];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(125) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_251,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_250 = [0xFFFD, 0xFFFD];
                    &raw const t_250
                })),
            };
            let t_253: [u8; 2] = [0xED, 0xBE];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(126) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_253,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_252 = [0xFFFD, 0xFFFD];
                    &raw const t_252
                })),
            };
            let t_255: [u8; 2] = [0xED, 0xBF];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(127) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_255,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_254 = [0xFFFD, 0xFFFD];
                    &raw const t_254
                })),
            };
            let t_257: [u8; 3] = [0xEF, 0xBF, 0xBE];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(128) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_257,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_256 = [0xFFFE];
                    &raw const t_256
                })),
            };
            let t_259: [u8; 3] = [0xEF, 0xBF, 0xBF];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(129) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_259,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_258 = [0xFFFF];
                    &raw const t_258
                })),
            };
            let t_261: [u8; 96] = [
                0xEF, 0xB7, 0x90, 0xEF, 0xB7, 0x91, 0xEF, 0xB7, 0x92, 0xEF, 0xB7, 0x93, 0xEF, 0xB7, 0x94, 0xEF, 0xB7,
                0x95, 0xEF, 0xB7, 0x96, 0xEF, 0xB7, 0x97, 0xEF, 0xB7, 0x98, 0xEF, 0xB7, 0x99, 0xEF, 0xB7, 0x9A, 0xEF,
                0xB7, 0x9B, 0xEF, 0xB7, 0x9C, 0xEF, 0xB7, 0x9D, 0xEF, 0xB7, 0x9E, 0xEF, 0xB7, 0x9F, 0xEF, 0xB7, 0xA0,
                0xEF, 0xB7, 0xA1, 0xEF, 0xB7, 0xA2, 0xEF, 0xB7, 0xA3, 0xEF, 0xB7, 0xA4, 0xEF, 0xB7, 0xA5, 0xEF, 0xB7,
                0xA6, 0xEF, 0xB7, 0xA7, 0xEF, 0xB7, 0xA8, 0xEF, 0xB7, 0xA9, 0xEF, 0xB7, 0xAA, 0xEF, 0xB7, 0xAB, 0xEF,
                0xB7, 0xAC, 0xEF, 0xB7, 0xAD, 0xEF, 0xB7, 0xAE, 0xEF, 0xB7, 0xAF,
            ];
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(130) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &raw const t_261,
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of({
                    t_260 = [
                        0xFDD0, 0xFDD1, 0xFDD2, 0xFDD3, 0xFDD4, 0xFDD5, 0xFDD6, 0xFDD7, 0xFDD8, 0xFDD9, 0xFDDA, 0xFDDB,
                        0xFDDC, 0xFDDD, 0xFDDE, 0xFDDF, 0xFDE0, 0xFDE1, 0xFDE2, 0xFDE3, 0xFDE4, 0xFDE5, 0xFDE6, 0xFDE7,
                        0xFDE8, 0xFDE9, 0xFDEA, 0xFDEB, 0xFDEC, 0xFDED, 0xFDEE, 0xFDEF,
                    ];
                    &raw const t_260
                })),
            };
            *(data as *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase)
                .add(131) = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
                    &[
                        0xF0, 0x9F, 0xBF, 0xBE, 0xF0, 0x9F, 0xBF, 0xBF, 0xF0, 0xAF, 0xBF, 0xBE, 0xF0, 0xAF, 0xBF, 0xBF,
                        0xF0, 0xBF, 0xBF, 0xBE, 0xF0, 0xBF, 0xBF, 0xBF, 0xF1, 0x8F, 0xBF, 0xBE, 0xF1, 0x8F, 0xBF, 0xBF,
                        0xF1, 0x9F, 0xBF, 0xBE, 0xF1, 0x9F, 0xBF, 0xBF, 0xF1, 0xAF, 0xBF, 0xBE, 0xF1, 0xAF, 0xBF, 0xBF,
                        0xF1, 0xBF, 0xBF, 0xBE, 0xF1, 0xBF, 0xBF, 0xBF, 0xF2, 0x8F, 0xBF, 0xBE, 0xF2, 0x8F, 0xBF, 0xBF,
                    ],
                )),
                unicode_expected: vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::<u32>::of(&[
                    0x1FFFE, 0x1FFFF, 0x2FFFE, 0x2FFFF, 0x3FFFE, 0x3FFFF, 0x4FFFE, 0x4FFFF, 0x5FFFE, 0x5FFFF, 0x6FFFE,
                    0x6FFFF, 0x7FFFE, 0x7FFFF, 0x8FFFE, 0x8FFFF,
                ])),
            };
        }
        let _data = rt::guard(data);
        for at_1 in rt::each_in(data) {
            rt::scoped!(
                UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase,
                test =
                    UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase::new_copy(at_1)
            );
            // For figuring out which test fails:
            rt::fprintf(*stderr.p(), c"test: ".as_ptr(), rt::va!());
            for b in rt::values(
                vector::<u8, allocator<u8>>::begin_mut(&raw mut test.bytes).__i,
                vector::<u8, allocator<u8>>::end_mut(&raw mut test.bytes).__i,
            ) {
                rt::fprintf(*stderr.p(), c"%x ".as_ptr(), rt::va!(b as i32));
            }
            rt::fprintf(*stderr.p(), c"\n".as_ptr(), rt::va!());
            rt::scoped!(vector<u32, allocator<u32>>, output_normal = vector::<u32, allocator<u32>>::new());
            decode_normally(&raw const test.bytes, &raw mut output_normal);
            check_eq_3!(
                vector::<u32, allocator<u32>>::size(&raw const output_normal),
                vector::<u32, allocator<u32>>::size(&raw const test.unicode_expected),
                c"output_normal.size() == test.unicode_expected.size()"
            );
            for i in 0..vector::<u32, allocator<u32>>::size(&raw const output_normal) {
                check_eq_2!(
                    *vector::<u32, allocator<u32>>::index_mut(&raw mut output_normal, i),
                    *vector::<u32, allocator<u32>>::index_mut(&raw mut test.unicode_expected, i),
                    c"output_normal[i] == test.unicode_expected[i]"
                );
            }
            rt::scoped!(vector<u32, allocator<u32>>, output_incremental = vector::<u32, allocator<u32>>::new());
            decode_incrementally(&raw const test.bytes, &raw mut output_incremental);
            check_eq_3!(
                vector::<u32, allocator<u32>>::size(&raw const output_incremental),
                vector::<u32, allocator<u32>>::size(&raw const test.unicode_expected),
                c"output_incremental.size() == test.unicode_expected.size()"
            );
            for i in 0..vector::<u32, allocator<u32>>::size(&raw const output_incremental) {
                check_eq_2!(
                    *vector::<u32, allocator<u32>>::index_mut(&raw mut output_incremental, i),
                    *vector::<u32, allocator<u32>>::index_mut(&raw mut test.unicode_expected, i),
                    c"output_incremental[i] == test.unicode_expected[i]"
                );
            }
            rt::scoped!(vector<u32, allocator<u32>>, output_utf16 = vector::<u32, allocator<u32>>::new());
            decode_utf16(&raw const test.bytes, &raw mut output_utf16);
            check_eq_3!(
                vector::<u32, allocator<u32>>::size(&raw const output_utf16),
                vector::<u32, allocator<u32>>::size(&raw const test.unicode_expected),
                c"output_utf16.size() == test.unicode_expected.size()"
            );
            for i in 0..vector::<u32, allocator<u32>>::size(&raw const output_utf16) {
                check_eq_2!(
                    *vector::<u32, allocator<u32>>::index_mut(&raw mut output_utf16, i),
                    *vector::<u32, allocator<u32>>::index_mut(&raw mut test.unicode_expected, i),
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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"UnicodeTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/strings/unicode-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 113)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/strings/unicode-unittest.cc".as_ptr(), 113), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/strings/unicode-unittest.cc".as_ptr(), 113), UniquePtrUnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTest>, UniquePtrUnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTest>(TestFactoryImpl::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTest>::new_unicode_test_incremental_utf8_decoding_vs_non_incremental_utf8_decoding_test())).0) as *mut TestFactoryBase)
    };
}

/// Unfortunately, V8 has two UTF-8 decoders. This test checks that they
/// produce the same result. This test was inspired by
/// https://www.cl.cam.ac.uk/~mgk25/ucs/examples/UTF-8-test.txt .
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
    pub bytes: vector<u8, allocator<u8>>,
    pub unicode_expected: vector<u32, allocator<u32>>,
}

impl UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self {
            bytes: vector::<u8, allocator<u8>>::new_copy_vector(&raw const (*other).bytes),
            unicode_expected: vector::<u32, allocator<u32>>::new_copy(&raw const (*other).unicode_expected),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<u32, allocator<u32>>::destroy(&raw mut (*this).unicode_expected);
        vector::<u8, allocator<u8>>::destroy(&raw mut (*this).bytes);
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
            rt::table!(UNICODE_TEST_INCREMENTAL_UTF8_DECODING_VS_NON_INCREMENTAL_UTF8_DECODING_TEST_VTABLE);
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
