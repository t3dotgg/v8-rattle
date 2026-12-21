// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/strings/unicode-unittest.cc

use std::ptr;
use crate::imports::stderr;
use crate::lib::algorithm::equal_wrap_iter;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::{
    UniquePtrUnicodeTestEncodeUtf16LikeOneCharacterAtATimeTest,
    UniquePtrUnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTest,
    UniquePtrUnicodeTestSurrogateOverrunsBufferTest, UniquePtrUnicodeTestUtf16BufferReuseTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::lib::vector::vector;
use crate::src::base::logging::{check, check_eq, check_eq_3};
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::base::vector::{vector_of, vector_of_vector_2};
use crate::src::strings::unicode::{Utf16, Utf8};
use crate::src::strings::unicode_decoder::{DecoderTraitsUtf8Decoder, Utf8Decoder};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{get_test_type_id, make_and_register_test_info};
use crate::third_party::utf8_decoder::utf8_decoder::Utf8DfaDecoder;
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn decode_normally(bytes: Ptr<vector<u8, allocator<u8>>>, output: Ptr<vector<u32, allocator<u32>>>) {
    let mut cursor: usize = 0;
    while cursor < bytes.size() {
        output.push_back_move(Utf8::value_of(bytes.data().add(cursor), bytes.size(), cursor.p()));
    }
}

pub unsafe fn decode_utf16(bytes: Ptr<vector<u8, allocator<u8>>>, output: Ptr<vector<u32, allocator<u32>>>) {
    let utf8_data = vector_of_vector_2(bytes);
    rt::local!(decoder = Utf8Decoder::construct(utf8_data));
    rt::scoped!(vector<u16, allocator<u16>>, utf16 = vector::<u16, allocator<u16>>::with_n(decoder.utf16_length() as usize));
    decoder.decode_u16::<{ Utf8DfaDecoder::ACCEPT }, Utf8DfaDecoder, { DecoderTraitsUtf8Decoder::ALLOW_INCOMPLETE_SEQUENCES }>(utf16.data_mut(), utf8_data);
    // Decode back into code points
    let mut i: usize = 0;
    while i < utf16.size() {
        let b = *utf16.index_mut(i);
        if Utf16::is_lead_surrogate(b as i32) {
            i += 1;
            output.push_back_move(Utf16::combine_surrogate_pair(b as u32, *utf16.index_mut(i) as u32) as u32);
        } else {
            output.push_back_move(b as u32);
        }
        i = i.wrapping_add(1);
    }
}

pub unsafe fn decode_incrementally(bytes: Ptr<vector<u8, allocator<u8>>>, output: Ptr<vector<u32, allocator<u32>>>) {
    let mut buffer: u32 = 0;
    let mut state = Utf8DfaDecoder::ACCEPT;
    let mut cursor = bytes.data();
    let end = bytes.data().add(bytes.size());
    while cursor < end {
        let result = Utf8::value_of_incremental(cursor.p(), state.p(), buffer.p());
        if result != Utf8::INCOMPLETE {
            output.push_back_copy(result);
        }
    }
    let result = Utf8::value_of_incremental_finish(state.p());
    if result != Utf8::BUFFER_EMPTY {
        output.push_back_copy(result);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnicodeTestUtf16BufferReuseTest {
    pub base: Test,
}

rt::derives!(UnicodeTestUtf16BufferReuseTest, base: Test);

impl UnicodeTestUtf16BufferReuseTest {
    pub unsafe fn test_body(&self) {
        // Not enough continuation bytes before string ends.
        rt::local!(data, [UnicodeTestUtf16BufferReuseTestTestBodyTestCase; 7]);
        {
            let mut t = rt::room!([u32; 1]);
            let mut t_2 = rt::room!([u32; 1]);
            let mut t_4 = rt::room!([u32; 1]);
            let mut t_6 = rt::room!([u32; 1]);
            let mut t_8 = rt::room!([u32; 1]);
            let mut t_10 = rt::room!([u32; 1]);
            let mut t_12: [u8; 1] = [0];
            *data.cast::<UnicodeTestUtf16BufferReuseTestTestBodyTestCase>().m() =
                UnicodeTestUtf16BufferReuseTestTestBodyTestCase {
                    bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_12.p().raw())),
                    unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                        t = [0];
                        t.p().raw()
                    })),
                };
            let mut t_3: [u8; 2] = [0xC2, 0x80];
            *data.cast::<UnicodeTestUtf16BufferReuseTestTestBodyTestCase>().add(1).m() =
                UnicodeTestUtf16BufferReuseTestTestBodyTestCase {
                    bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_3.p().raw())),
                    unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                        t_2 = [0x80];
                        t_2.p().raw()
                    })),
                };
            let mut t_5: [u8; 3] = [0xE0, 0xA0, 0x80];
            *data.cast::<UnicodeTestUtf16BufferReuseTestTestBodyTestCase>().add(2).m() =
                UnicodeTestUtf16BufferReuseTestTestBodyTestCase {
                    bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_5.p().raw())),
                    unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                        t_4 = [0x800];
                        t_4.p().raw()
                    })),
                };
            let mut t_7: [u8; 4] = [0xF0, 0x90, 0x80, 0x80];
            *data.cast::<UnicodeTestUtf16BufferReuseTestTestBodyTestCase>().add(3).m() =
                UnicodeTestUtf16BufferReuseTestTestBodyTestCase {
                    bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_7.p().raw())),
                    unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                        t_6 = [0x10000];
                        t_6.p().raw()
                    })),
                };
            let mut t_9: [u8; 3] = [0xE0, 0xA0, 0x80];
            *data.cast::<UnicodeTestUtf16BufferReuseTestTestBodyTestCase>().add(4).m() =
                UnicodeTestUtf16BufferReuseTestTestBodyTestCase {
                    bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_9.p().raw())),
                    unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                        t_8 = [0x800];
                        t_8.p().raw()
                    })),
                };
            let mut t_11: [u8; 2] = [0xC2, 0x80];
            *data.cast::<UnicodeTestUtf16BufferReuseTestTestBodyTestCase>().add(5).m() =
                UnicodeTestUtf16BufferReuseTestTestBodyTestCase {
                    bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_11.p().raw())),
                    unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                        t_10 = [0x80];
                        t_10.p().raw()
                    })),
                };
            *data.cast::<UnicodeTestUtf16BufferReuseTestTestBodyTestCase>().add(6).m() =
                UnicodeTestUtf16BufferReuseTestTestBodyTestCase {
                    bytes: vector::from_initializer_list(initializer_list::<u8>::of(&[0])),
                    unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of(&[0])),
                };
        }
        let _data = rt::guard(data);
        for at_1 in rt::each_in(data) {
            rt::scoped!(
                UnicodeTestUtf16BufferReuseTestTestBodyTestCase,
                test = UnicodeTestUtf16BufferReuseTestTestBodyTestCase::new_copy(at_1)
            );
            // For figuring out which test fails:
            rt::fprintf(*stderr.p(), c"test: ".p(), rt::va!());
            for b in rt::values(test.bytes.begin_mut().__i, test.bytes.end_mut().__i) {
                rt::fprintf(*stderr.p(), c"%x ".p(), rt::va!(b as i32));
            }
            rt::fprintf(*stderr.p(), c"\n".p(), rt::va!());
            rt::scoped!(vector<u32, allocator<u32>>, output_utf16 = vector::<u32, allocator<u32>>::new());
            decode_utf16(test.bytes.p(), output_utf16.p());
            check_eq!(
                output_utf16.size(),
                test.unicode_expected.size(),
                c"output_utf16.size() == test.unicode_expected.size()"
            );
            for i in 0..output_utf16.size() {
                check_eq!(
                    *output_utf16.index_mut(i),
                    *test.unicode_expected.index_mut(i),
                    c"output_utf16[i] == test.unicode_expected[i]"
                );
            }
        }
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"UnicodeTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Utf16BufferReuse".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/strings/unicode-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    71,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/strings/unicode-unittest.cc".p(),
                71,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/strings/unicode-unittest.cc".p(),
                71,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrUnicodeTestUtf16BufferReuseTest>(
                    TestFactoryImpl::<UnicodeTestUtf16BufferReuseTest>::new_unicode_test_utf16_buffer_reuse_test(),
                ))
                .0,
            )
            .release()
            .cast(),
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
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self {
            bytes: vector::new_copy(other.bytes.p()),
            unicode_expected: vector::new_copy(other.unicode_expected.p()),
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.unicode_expected.destroy();
        self.bytes.destroy();
    }
}

impl rt::Destroy for UnicodeTestUtf16BufferReuseTestTestBodyTestCase {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnicodeTestUtf16BufferReuseTestTestBodyTestCase) {
        UnicodeTestUtf16BufferReuseTestTestBodyTestCase::destroy(&*this)
    }
}

impl UnicodeTestUtf16BufferReuseTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(UNICODE_TEST_UTF16_BUFFER_REUSE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: UnicodeTestUtf16BufferReuseTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnicodeTestSurrogateOverrunsBufferTest {
    pub base: Test,
}

rt::derives!(UnicodeTestSurrogateOverrunsBufferTest, base: Test);

impl UnicodeTestSurrogateOverrunsBufferTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(vector<u32, allocator<u32>>, output_utf16 = vector::<u32, allocator<u32>>::new());
        // Not enough continuation bytes before string ends.
        decode_utf16(
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::<u8>::of(&[
                    0, 0xF0, 0x90, 0x80, 0x80, 0,
                ])))
                .0,
            ),
            output_utf16.p(),
        );
        check_eq_3!(*output_utf16.index_mut(0), 0, c"output_utf16[0] == 0x00");
        check_eq_3!(*output_utf16.index_mut(1), 0x10000, c"output_utf16[1] == 0x10000");
        check_eq_3!(*output_utf16.index_mut(0), 0, c"output_utf16[0] == 0x00");
    }
}

pub static UNICODE_TEST_SURROGATE_OVERRUNS_BUFFER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_unicode_test_surrogate_overruns_buffer_test_test_info() {
    *UNICODE_TEST_SURROGATE_OVERRUNS_BUFFER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"UnicodeTest".p(), rt::zeroed!(allocator<i8>))).0), c"SurrogateOverrunsBuffer".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/strings/unicode-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 105)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/strings/unicode-unittest.cc".p(), 105), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/strings/unicode-unittest.cc".p(), 105), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrUnicodeTestSurrogateOverrunsBufferTest>(TestFactoryImpl::<UnicodeTestSurrogateOverrunsBufferTest>::new_unicode_test_surrogate_overruns_buffer_test())).0).release().cast())
    };
}

impl UnicodeTestSurrogateOverrunsBufferTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(UNICODE_TEST_SURROGATE_OVERRUNS_BUFFER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: UnicodeTestSurrogateOverrunsBufferTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnicodeTestEncodeUtf16LikeOneCharacterAtATimeTest {
    pub base: Test,
}

rt::derives!(UnicodeTestEncodeUtf16LikeOneCharacterAtATimeTest, base: Test);

impl UnicodeTestEncodeUtf16LikeOneCharacterAtATimeTest {
    pub unsafe fn test_body(&self) {
        // Long strings are encoded with simdutf, as far as they fit for sure and up
        // to the first unpaired surrogate. This must not make a difference.
        rt::local!(rng = RandomNumberGenerator::construct_with_seed(1));
        // The kinds of characters: ASCII, two bytes, three bytes, pairs of
        // surrogates, single surrogates.
        let mut kinds: i32 = 1;
        while kinds <= 5 {
            {
                rt::local!(t, [i32; 8]);
                *t.cast::<i32>().m() = 0;
                *t.cast::<i32>().add(1).m() = 1;
                *t.cast::<i32>().add(2).m() = 31;
                *t.cast::<i32>().add(3).m() = 32;
                *t.cast::<i32>().add(4).m() = 33;
                *t.cast::<i32>().add(5).m() = 48;
                *t.cast::<i32>().add(6).m() = 97;
                *t.cast::<i32>().add(7).m() = 200;
                let range = initializer_list::<i32>::of(t.raw());
                for at_1 in rt::each(range.begin(), range.end()) {
                    let length = *at_1 as usize;
                    rt::scoped!(vector<u16, allocator<u16>>, string = vector::<u16, allocator<u16>>::new());
                    while string.size() < length {
                        match rng.next_int_with_max(kinds) {
                            0 => {
                                string.push_back_move(rng.next_int_with_max(0x80) as u16);
                            }
                            1 => {
                                string.push_back_move(0x80i32.wrapping_add(rng.next_int_with_max(0x780)) as u16);
                            }
                            2 => {
                                string.push_back_move(0x800i32.wrapping_add(rng.next_int_with_max(0xD000)) as u16);
                            }
                            3 => {
                                string.push_back_move(0xD800i32.wrapping_add(rng.next_int_with_max(0x400)) as u16);
                                string.push_back_move(0xDC00i32.wrapping_add(rng.next_int_with_max(0x400)) as u16);
                            }
                            4 => {
                                // Few, so that most strings have some valid characters before.
                                if rng.next_int_with_max(20) == 0 {
                                    string.push_back_move(0xD800i32.wrapping_add(rng.next_int_with_max(0x800)) as u16);
                                }
                            }
                            _ => {}
                        }
                    }
                    let mut capacity: usize = 1;
                    while capacity <= 3usize.wrapping_mul(length).wrapping_add(2) {
                        {
                            let write_null = rng.next_bool();
                            let replace_invalid = rng.next_bool();
                            rt::scoped!(vector<i8, allocator<i8>>, expected = vector::<i8, allocator<i8>>::new());
                            let mut read: usize = 0;
                            while read < string.size() {
                                let mut character = *string.index_mut(read) as u32;
                                let mut units: usize = 1;
                                if read + 1 < string.size()
                                    && Utf16::is_surrogate_pair(
                                        *string.index_mut(read) as i32,
                                        *string.index_mut(read + 1) as i32,
                                    )
                                {
                                    character = Utf16::combine_surrogate_pair(
                                        *string.index_mut(read) as u32,
                                        *string.index_mut(read + 1) as u32,
                                    ) as u32;
                                    units = 2;
                                }
                                let mut bytes = rt::room!([i8; Utf8::MAX_ENCODED_SIZE as usize]);
                                let size = Utf8::encode(
                                    bytes.p().cast(),
                                    character,
                                    Utf16::NO_PREVIOUS_CHARACTER,
                                    replace_invalid,
                                ) as usize;
                                if expected.size().wrapping_add(size) > capacity.wrapping_sub(write_null as usize) {
                                    break;
                                }
                                expected.insert_copy_with_last_ptr(
                                    __wrap_iter::from_ptr(expected.end_mut()),
                                    bytes.p().cast(),
                                    bytes.p().cast::<i8>().add(size),
                                );
                                read = read.wrapping_add(units);
                            }
                            if write_null {
                                expected.push_back_move(0);
                            }
                            let untouched: i8 = 0x55;
                            rt::scoped!(vector<i8, allocator<i8>>, buffer = vector::with_n_and_value_2(capacity.wrapping_add(64), untouched.p()));
                            let result = Utf8::encode_vector_u16(
                                vector_of(string.p()).to_vector(),
                                buffer.data_mut(),
                                capacity,
                                write_null,
                                replace_invalid,
                            );
                            check_eq!(
                                expected.size(),
                                result.bytes_written,
                                c"expected.size() == result.bytes_written"
                            );
                            check_eq!(read, result.characters_processed, c"read == result.characters_processed");
                            check!(
                                equal_wrap_iter(expected.begin_mut(), expected.end_mut(), buffer.begin_mut()),
                                c"std::equal(expected.begin(), expected.end(), buffer.begin())"
                            );
                            for i in capacity..buffer.size() {
                                check_eq!(untouched, *buffer.index_mut(i), c"kUntouched == buffer[i]");
                            }
                        }
                        capacity = capacity.wrapping_add(1);
                    }
                }
            }
            kinds += 1;
        }
    }
}

pub static UNICODE_TEST_ENCODE_UTF16_LIKE_ONE_CHARACTER_AT_A_TIME_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_unicode_test_encode_utf16_like_one_character_at_a_time_test_test_info() {
    *UNICODE_TEST_ENCODE_UTF16_LIKE_ONE_CHARACTER_AT_A_TIME_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"UnicodeTest".p(), rt::zeroed!(allocator<i8>))).0), c"EncodeUtf16LikeOneCharacterAtATime".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/strings/unicode-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 114)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/strings/unicode-unittest.cc".p(), 114), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/strings/unicode-unittest.cc".p(), 114), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrUnicodeTestEncodeUtf16LikeOneCharacterAtATimeTest>(TestFactoryImpl::<UnicodeTestEncodeUtf16LikeOneCharacterAtATimeTest>::new_unicode_test_encode_utf16_like_one_character_at_a_time_test())).0).release().cast())
    };
}

impl UnicodeTestEncodeUtf16LikeOneCharacterAtATimeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(UNICODE_TEST_ENCODE_UTF16_LIKE_ONE_CHARACTER_AT_A_TIME_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnicodeTestEncodeUtf16LikeOneCharacterAtATimeTestVtable {
    pub destroy: unsafe fn(*mut UnicodeTestEncodeUtf16LikeOneCharacterAtATimeTest),
    pub delete: unsafe fn(*mut UnicodeTestEncodeUtf16LikeOneCharacterAtATimeTest),
    pub set_up: unsafe fn(*mut UnicodeTestEncodeUtf16LikeOneCharacterAtATimeTest),
    pub tear_down: unsafe fn(*mut UnicodeTestEncodeUtf16LikeOneCharacterAtATimeTest),
    pub test_body: unsafe fn(*mut UnicodeTestEncodeUtf16LikeOneCharacterAtATimeTest),
    pub setup: unsafe fn(*mut UnicodeTestEncodeUtf16LikeOneCharacterAtATimeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static UNICODE_TEST_ENCODE_UTF16_LIKE_ONE_CHARACTER_AT_A_TIME_TEST_VTABLE: rt::Const<(
    rt::VTable<UnicodeTestEncodeUtf16LikeOneCharacterAtATimeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: UnicodeTestEncodeUtf16LikeOneCharacterAtATimeTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTest {
    pub base: Test,
}

rt::derives!(UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTest, base: Test);

impl UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTest {
    pub unsafe fn test_body(&self) {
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
            let mut t_262: [u8; 11] = [0xCE, 0xBA, 0xE1, 0xBD, 0xB9, 0xCF, 0x83, 0xCE, 0xBC, 0xCE, 0xB5];
            *data.cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>().m() =
                UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                    bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_262.p().raw())),
                    unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                        t = [0x3BA, 0x1F79, 0x3C3, 0x3BC, 0x3B5];
                        t.p().raw()
                    })),
                };
            let mut t_3: [u8; 1] = [0];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(1)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_3.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_2 = [0];
                    t_2.p().raw()
                })),
            };
            let mut t_5: [u8; 2] = [0xC2, 0x80];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(2)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_5.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_4 = [0x80];
                    t_4.p().raw()
                })),
            };
            let mut t_7: [u8; 3] = [0xE0, 0xA0, 0x80];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(3)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_7.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_6 = [0x800];
                    t_6.p().raw()
                })),
            };
            let mut t_9: [u8; 4] = [0xF0, 0x90, 0x80, 0x80];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(4)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_9.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_8 = [0x10000];
                    t_8.p().raw()
                })),
            };
            let mut t_11: [u8; 5] = [0xF8, 0x88, 0x80, 0x80, 0x80];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(5)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_11.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_10 = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
                    t_10.p().raw()
                })),
            };
            let mut t_13: [u8; 6] = [0xFC, 0x84, 0x80, 0x80, 0x80, 0x80];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(6)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_13.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_12 = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
                    t_12.p().raw()
                })),
            };
            let mut t_15: [u8; 1] = [0x7F];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(7)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_15.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_14 = [0x7F];
                    t_14.p().raw()
                })),
            };
            let mut t_17: [u8; 2] = [0xDF, 0xBF];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(8)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_17.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_16 = [0x7FF];
                    t_16.p().raw()
                })),
            };
            let mut t_19: [u8; 3] = [0xEF, 0xBF, 0xBF];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(9)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_19.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_18 = [0xFFFF];
                    t_18.p().raw()
                })),
            };
            let mut t_21: [u8; 4] = [0xF7, 0xBF, 0xBF, 0xBF];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(10)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_21.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_20 = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
                    t_20.p().raw()
                })),
            };
            let mut t_23: [u8; 5] = [0xFB, 0xBF, 0xBF, 0xBF, 0xBF];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(11)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_23.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_22 = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
                    t_22.p().raw()
                })),
            };
            let mut t_25: [u8; 6] = [0xFD, 0xBF, 0xBF, 0xBF, 0xBF, 0xBF];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(12)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_25.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_24 = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
                    t_24.p().raw()
                })),
            };
            let mut t_27: [u8; 3] = [0xED, 0x9F, 0xBF];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(13)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_27.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_26 = [0xD7FF];
                    t_26.p().raw()
                })),
            };
            let mut t_29: [u8; 3] = [0xEE, 0x80, 0x80];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(14)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_29.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_28 = [0xE000];
                    t_28.p().raw()
                })),
            };
            let mut t_31: [u8; 3] = [0xEF, 0xBF, 0xBD];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(15)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_31.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_30 = [0xFFFD];
                    t_30.p().raw()
                })),
            };
            let mut t_33: [u8; 4] = [0xF4, 0x8F, 0xBF, 0xBF];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(16)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_33.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_32 = [0x10FFFF];
                    t_32.p().raw()
                })),
            };
            let mut t_35: [u8; 4] = [0xF4, 0x90, 0x80, 0x80];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(17)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_35.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_34 = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
                    t_34.p().raw()
                })),
            };
            let mut t_37: [u8; 1] = [0x80];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(18)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_37.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_36 = [0xFFFD];
                    t_36.p().raw()
                })),
            };
            let mut t_39: [u8; 1] = [0xBF];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(19)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_39.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_38 = [0xFFFD];
                    t_38.p().raw()
                })),
            };
            let mut t_41: [u8; 2] = [0x80, 0xBF];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(20)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_41.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_40 = [0xFFFD, 0xFFFD];
                    t_40.p().raw()
                })),
            };
            let mut t_43: [u8; 3] = [0x80, 0xBF, 0x80];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(21)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_43.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_42 = [0xFFFD, 0xFFFD, 0xFFFD];
                    t_42.p().raw()
                })),
            };
            let mut t_45: [u8; 4] = [0x80, 0xBF, 0x80, 0xBF];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(22)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_45.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_44 = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
                    t_44.p().raw()
                })),
            };
            let mut t_47: [u8; 5] = [0x80, 0xBF, 0x80, 0xBF, 0x80];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(23)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_47.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_46 = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
                    t_46.p().raw()
                })),
            };
            let mut t_49: [u8; 6] = [0x80, 0xBF, 0x80, 0xBF, 0x80, 0xBF];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(24)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_49.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_48 = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
                    t_48.p().raw()
                })),
            };
            let mut t_51: [u8; 7] = [0x80, 0xBF, 0x80, 0xBF, 0x80, 0xBF, 0xBF];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(25)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_51.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_50 = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
                    t_50.p().raw()
                })),
            };
            let mut t_53: [u8; 64] = [
                0x80, 0x81, 0x82, 0x83, 0x84, 0x85, 0x86, 0x87, 0x88, 0x89, 0x8A, 0x8B, 0x8C, 0x8D, 0x8E, 0x8F, 0x90,
                0x91, 0x92, 0x93, 0x94, 0x95, 0x96, 0x97, 0x98, 0x99, 0x9A, 0x9B, 0x9C, 0x9D, 0x9E, 0x9F, 0xA0, 0xA1,
                0xA2, 0xA3, 0xA4, 0xA5, 0xA6, 0xA7, 0xA8, 0xA9, 0xAA, 0xAB, 0xAC, 0xAD, 0xAE, 0xAF, 0xB0, 0xB1, 0xB2,
                0xB3, 0xB4, 0xB5, 0xB6, 0xB7, 0xB8, 0xB9, 0xBA, 0xBB, 0xBC, 0xBD, 0xBE, 0xBF,
            ];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(26)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_53.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_52 = [
                        0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD,
                        0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD,
                        0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD,
                        0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD,
                        0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD,
                        0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD,
                    ];
                    t_52.p().raw()
                })),
            };
            let mut t_55: [u8; 128] = [
                0xD0, 0x80, 0xD0, 0x81, 0xD0, 0x82, 0xD0, 0x83, 0xD0, 0x84, 0xD0, 0x85, 0xD0, 0x86, 0xD0, 0x87, 0xD0,
                0x88, 0xD0, 0x89, 0xD0, 0x8A, 0xD0, 0x8B, 0xD0, 0x8C, 0xD0, 0x8D, 0xD0, 0x8E, 0xD0, 0x8F, 0xD0, 0x90,
                0xD0, 0x91, 0xD0, 0x92, 0xD0, 0x93, 0xD0, 0x94, 0xD0, 0x95, 0xD0, 0x96, 0xD0, 0x97, 0xD0, 0x98, 0xD0,
                0x99, 0xD0, 0x9A, 0xD0, 0x9B, 0xD0, 0x9C, 0xD0, 0x9D, 0xD0, 0x9E, 0xD0, 0x9F, 0xD0, 0xA0, 0xD0, 0xA1,
                0xD0, 0xA2, 0xD0, 0xA3, 0xD0, 0xA4, 0xD0, 0xA5, 0xD0, 0xA6, 0xD0, 0xA7, 0xD0, 0xA8, 0xD0, 0xA9, 0xD0,
                0xAA, 0xD0, 0xAB, 0xD0, 0xAC, 0xD0, 0xAD, 0xD0, 0xAE, 0xD0, 0xAF, 0xD0, 0xB0, 0xD0, 0xB1, 0xD0, 0xB2,
                0xD0, 0xB3, 0xD0, 0xB4, 0xD0, 0xB5, 0xD0, 0xB6, 0xD0, 0xB7, 0xD0, 0xB8, 0xD0, 0xB9, 0xD0, 0xBA, 0xD0,
                0xBB, 0xD0, 0xBC, 0xD0, 0xBD, 0xD0, 0xBE, 0xD0, 0xBF,
            ];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(27)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_55.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_54 = [
                        0x400, 0x401, 0x402, 0x403, 0x404, 0x405, 0x406, 0x407, 0x408, 0x409, 0x40A, 0x40B, 0x40C,
                        0x40D, 0x40E, 0x40F, 0x410, 0x411, 0x412, 0x413, 0x414, 0x415, 0x416, 0x417, 0x418, 0x419,
                        0x41A, 0x41B, 0x41C, 0x41D, 0x41E, 0x41F, 0x420, 0x421, 0x422, 0x423, 0x424, 0x425, 0x426,
                        0x427, 0x428, 0x429, 0x42A, 0x42B, 0x42C, 0x42D, 0x42E, 0x42F, 0x430, 0x431, 0x432, 0x433,
                        0x434, 0x435, 0x436, 0x437, 0x438, 0x439, 0x43A, 0x43B, 0x43C, 0x43D, 0x43E, 0x43F,
                    ];
                    t_54.p().raw()
                })),
            };
            let mut t_57: [u8; 64] = [
                0xC0, 0x20, 0xC1, 0x20, 0xC2, 0x20, 0xC3, 0x20, 0xC4, 0x20, 0xC5, 0x20, 0xC6, 0x20, 0xC7, 0x20, 0xC8,
                0x20, 0xC9, 0x20, 0xCA, 0x20, 0xCB, 0x20, 0xCC, 0x20, 0xCD, 0x20, 0xCE, 0x20, 0xCF, 0x20, 0xD0, 0x20,
                0xD1, 0x20, 0xD2, 0x20, 0xD3, 0x20, 0xD4, 0x20, 0xD5, 0x20, 0xD6, 0x20, 0xD7, 0x20, 0xD8, 0x20, 0xD9,
                0x20, 0xDA, 0x20, 0xDB, 0x20, 0xDC, 0x20, 0xDD, 0x20, 0xDE, 0x20, 0xDF, 0x20,
            ];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(28)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_57.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_56 = [
                        0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD,
                        0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20,
                        0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD,
                        0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20,
                        0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20,
                    ];
                    t_56.p().raw()
                })),
            };
            let mut t_59: [u8; 32] = [
                0xE0, 0x20, 0xE1, 0x20, 0xE2, 0x20, 0xE3, 0x20, 0xE4, 0x20, 0xE5, 0x20, 0xE6, 0x20, 0xE7, 0x20, 0xE8,
                0x20, 0xE9, 0x20, 0xEA, 0x20, 0xEB, 0x20, 0xEC, 0x20, 0xED, 0x20, 0xEE, 0x20, 0xEF, 0x20,
            ];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(29)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_59.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_58 = [
                        0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD,
                        0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20,
                        0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20,
                    ];
                    t_58.p().raw()
                })),
            };
            let mut t_61: [u8; 16] =
                [0xF0, 0x20, 0xF1, 0x20, 0xF2, 0x20, 0xF3, 0x20, 0xF4, 0x20, 0xF5, 0x20, 0xF6, 0x20, 0xF7, 0x20];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(30)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_61.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_60 = [
                        0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD,
                        0x20, 0xFFFD, 0x20,
                    ];
                    t_60.p().raw()
                })),
            };
            let mut t_63: [u8; 8] = [0xF8, 0x20, 0xF9, 0x20, 0xFA, 0x20, 0xFB, 0x20];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(31)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_63.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_62 = [0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20, 0xFFFD, 0x20];
                    t_62.p().raw()
                })),
            };
            let mut t_65: [u8; 4] = [0xFC, 0x20, 0xFD, 0x20];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(32)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_65.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_64 = [0xFFFD, 0x20, 0xFFFD, 0x20];
                    t_64.p().raw()
                })),
            };
            let mut t_67: [u8; 1] = [0xC0];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(33)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_67.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_66 = [0xFFFD];
                    t_66.p().raw()
                })),
            };
            let mut t_69: [u8; 1] = [0xDF];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(34)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_69.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_68 = [0xFFFD];
                    t_68.p().raw()
                })),
            };
            let mut t_71: [u8; 2] = [0xE8, 0x80];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(35)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_71.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_70 = [0xFFFD];
                    t_70.p().raw()
                })),
            };
            let mut t_73: [u8; 2] = [0xE0, 0xBF];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(36)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_73.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_72 = [0xFFFD];
                    t_72.p().raw()
                })),
            };
            let mut t_75: [u8; 2] = [0xEF, 0xBF];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(37)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_75.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_74 = [0xFFFD];
                    t_74.p().raw()
                })),
            };
            let mut t_77: [u8; 2] = [0xE0, 0x80];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(38)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_77.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_76 = [0xFFFD, 0xFFFD];
                    t_76.p().raw()
                })),
            };
            let mut t_79: [u8; 3] = [0xF1, 0x80, 0x80];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(39)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_79.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_78 = [0xFFFD];
                    t_78.p().raw()
                })),
            };
            let mut t_81: [u8; 3] = [0xF4, 0x8F, 0xBF];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(40)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_81.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_80 = [0xFFFD];
                    t_80.p().raw()
                })),
            };
            let mut t_83: [u8; 3] = [0xF0, 0x80, 0x80];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(41)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_83.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_82 = [0xFFFD, 0xFFFD, 0xFFFD];
                    t_82.p().raw()
                })),
            };
            let mut t_85: [u8; 4] = [0xF8, 0x80, 0x80, 0x80];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(42)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_85.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_84 = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
                    t_84.p().raw()
                })),
            };
            let mut t_87: [u8; 4] = [0xFB, 0xBF, 0xBF, 0xBF];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(43)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_87.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_86 = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
                    t_86.p().raw()
                })),
            };
            let mut t_89: [u8; 5] = [0xFC, 0x80, 0x80, 0x80, 0x80];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(44)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_89.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_88 = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
                    t_88.p().raw()
                })),
            };
            let mut t_91: [u8; 5] = [0xFD, 0xBF, 0xBF, 0xBF, 0xBF];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(45)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_91.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_90 = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
                    t_90.p().raw()
                })),
            };
            let mut t_93: [u8; 37] = [
                0xC0, 0xDF, 0xE8, 0x80, 0xE0, 0xBF, 0xEF, 0xBF, 0xE0, 0x80, 0xF1, 0x80, 0x80, 0xF4, 0x8F, 0xBF, 0xF0,
                0x80, 0x80, 0xF8, 0x80, 0x80, 0x80, 0xFB, 0xBF, 0xBF, 0xBF, 0xFC, 0x80, 0x80, 0x80, 0x80, 0xFD, 0xBF,
                0xBF, 0xBF, 0xBF,
            ];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(46)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_93.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_92 = [
                        0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD,
                        0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD,
                        0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD,
                    ];
                    t_92.p().raw()
                })),
            };
            let mut t_95: [u8; 2] = [0xC0, 0x20];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(47)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_95.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_94 = [0xFFFD, 0x20];
                    t_94.p().raw()
                })),
            };
            let mut t_97: [u8; 2] = [0xDF, 0x20];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(48)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_97.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_96 = [0xFFFD, 0x20];
                    t_96.p().raw()
                })),
            };
            let mut t_99: [u8; 3] = [0xE8, 0x80, 0x20];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(49)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_99.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_98 = [0xFFFD, 0x20];
                    t_98.p().raw()
                })),
            };
            let mut t_101: [u8; 3] = [0xE0, 0xBF, 0x20];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(50)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_101.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_100 = [0xFFFD, 0x20];
                    t_100.p().raw()
                })),
            };
            let mut t_103: [u8; 3] = [0xEF, 0xBF, 0x20];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(51)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_103.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_102 = [0xFFFD, 0x20];
                    t_102.p().raw()
                })),
            };
            let mut t_105: [u8; 3] = [0xE0, 0x80, 0x20];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(52)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_105.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_104 = [0xFFFD, 0xFFFD, 0x20];
                    t_104.p().raw()
                })),
            };
            let mut t_107: [u8; 4] = [0xF1, 0x80, 0x80, 0x20];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(53)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_107.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_106 = [0xFFFD, 0x20];
                    t_106.p().raw()
                })),
            };
            let mut t_109: [u8; 4] = [0xF4, 0x8F, 0xBF, 0x20];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(54)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_109.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_108 = [0xFFFD, 0x20];
                    t_108.p().raw()
                })),
            };
            let mut t_111: [u8; 4] = [0xF0, 0x80, 0x80, 0x20];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(55)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_111.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_110 = [0xFFFD, 0xFFFD, 0xFFFD, 0x20];
                    t_110.p().raw()
                })),
            };
            let mut t_113: [u8; 5] = [0xF8, 0x80, 0x80, 0x80, 0x20];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(56)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_113.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_112 = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0x20];
                    t_112.p().raw()
                })),
            };
            let mut t_115: [u8; 5] = [0xFB, 0xBF, 0xBF, 0xBF, 0x20];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(57)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_115.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_114 = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0x20];
                    t_114.p().raw()
                })),
            };
            let mut t_117: [u8; 6] = [0xFC, 0x80, 0x80, 0x80, 0x80, 0x20];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(58)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_117.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_116 = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0x20];
                    t_116.p().raw()
                })),
            };
            let mut t_119: [u8; 6] = [0xFD, 0xBF, 0xBF, 0xBF, 0xBF, 0x20];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(59)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_119.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_118 = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0x20];
                    t_118.p().raw()
                })),
            };
            let mut t_121: [u8; 1] = [0xFE];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(60)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_121.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_120 = [0xFFFD];
                    t_120.p().raw()
                })),
            };
            let mut t_123: [u8; 1] = [0xFF];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(61)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_123.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_122 = [0xFFFD];
                    t_122.p().raw()
                })),
            };
            let mut t_125: [u8; 4] = [0xFE, 0xFE, 0xFF, 0xFF];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(62)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_125.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_124 = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
                    t_124.p().raw()
                })),
            };
            let mut t_127: [u8; 1] = [0xC0];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(63)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_127.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_126 = [0xFFFD];
                    t_126.p().raw()
                })),
            };
            let mut t_129: [u8; 2] = [0xC0, 0xAA];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(64)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_129.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_128 = [0xFFFD, 0xFFFD];
                    t_128.p().raw()
                })),
            };
            let mut t_131: [u8; 1] = [0xC1];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(65)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_131.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_130 = [0xFFFD];
                    t_130.p().raw()
                })),
            };
            let mut t_133: [u8; 2] = [0xC1, 0xAA];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(66)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_133.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_132 = [0xFFFD, 0xFFFD];
                    t_132.p().raw()
                })),
            };
            let mut t_135: [u8; 1] = [0xF5];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(67)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_135.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_134 = [0xFFFD];
                    t_134.p().raw()
                })),
            };
            let mut t_137: [u8; 4] = [0xF5, 0xAA, 0xAA, 0xAA];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(68)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_137.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_136 = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
                    t_136.p().raw()
                })),
            };
            let mut t_139: [u8; 1] = [0xF6];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(69)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_139.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_138 = [0xFFFD];
                    t_138.p().raw()
                })),
            };
            let mut t_141: [u8; 4] = [0xF6, 0xAA, 0xAA, 0xAA];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(70)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_141.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_140 = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
                    t_140.p().raw()
                })),
            };
            let mut t_143: [u8; 1] = [0xF7];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(71)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_143.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_142 = [0xFFFD];
                    t_142.p().raw()
                })),
            };
            let mut t_145: [u8; 4] = [0xF7, 0xAA, 0xAA, 0xAA];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(72)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_145.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_144 = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
                    t_144.p().raw()
                })),
            };
            let mut t_147: [u8; 1] = [0xF8];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(73)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_147.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_146 = [0xFFFD];
                    t_146.p().raw()
                })),
            };
            let mut t_149: [u8; 4] = [0xF8, 0xAA, 0xAA, 0xAA];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(74)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_149.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_148 = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
                    t_148.p().raw()
                })),
            };
            let mut t_151: [u8; 1] = [0xF9];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(75)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_151.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_150 = [0xFFFD];
                    t_150.p().raw()
                })),
            };
            let mut t_153: [u8; 4] = [0xF9, 0xAA, 0xAA, 0xAA];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(76)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_153.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_152 = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
                    t_152.p().raw()
                })),
            };
            let mut t_155: [u8; 1] = [0xFA];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(77)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_155.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_154 = [0xFFFD];
                    t_154.p().raw()
                })),
            };
            let mut t_157: [u8; 4] = [0xFA, 0xAA, 0xAA, 0xAA];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(78)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_157.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_156 = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
                    t_156.p().raw()
                })),
            };
            let mut t_159: [u8; 1] = [0xFB];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(79)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_159.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_158 = [0xFFFD];
                    t_158.p().raw()
                })),
            };
            let mut t_161: [u8; 4] = [0xFB, 0xAA, 0xAA, 0xAA];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(80)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_161.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_160 = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
                    t_160.p().raw()
                })),
            };
            let mut t_163: [u8; 1] = [0xFC];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(81)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_163.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_162 = [0xFFFD];
                    t_162.p().raw()
                })),
            };
            let mut t_165: [u8; 4] = [0xFC, 0xAA, 0xAA, 0xAA];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(82)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_165.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_164 = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
                    t_164.p().raw()
                })),
            };
            let mut t_167: [u8; 1] = [0xFD];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(83)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_167.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_166 = [0xFFFD];
                    t_166.p().raw()
                })),
            };
            let mut t_169: [u8; 4] = [0xFD, 0xAA, 0xAA, 0xAA];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(84)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_169.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_168 = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
                    t_168.p().raw()
                })),
            };
            let mut t_171: [u8; 1] = [0xFE];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(85)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_171.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_170 = [0xFFFD];
                    t_170.p().raw()
                })),
            };
            let mut t_173: [u8; 4] = [0xFE, 0xAA, 0xAA, 0xAA];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(86)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_173.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_172 = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
                    t_172.p().raw()
                })),
            };
            let mut t_175: [u8; 1] = [0xFF];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(87)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_175.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_174 = [0xFFFD];
                    t_174.p().raw()
                })),
            };
            let mut t_177: [u8; 4] = [0xFF, 0xAA, 0xAA, 0xAA];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(88)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_177.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_176 = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
                    t_176.p().raw()
                })),
            };
            let mut t_179: [u8; 2] = [0xC0, 0xAF];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(89)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_179.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_178 = [0xFFFD, 0xFFFD];
                    t_178.p().raw()
                })),
            };
            let mut t_181: [u8; 3] = [0xE0, 0x80, 0xAF];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(90)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_181.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_180 = [0xFFFD, 0xFFFD, 0xFFFD];
                    t_180.p().raw()
                })),
            };
            let mut t_183: [u8; 4] = [0xF0, 0x80, 0x80, 0xAF];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(91)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_183.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_182 = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
                    t_182.p().raw()
                })),
            };
            let mut t_185: [u8; 5] = [0xF8, 0x80, 0x80, 0x80, 0xAF];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(92)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_185.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_184 = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
                    t_184.p().raw()
                })),
            };
            let mut t_187: [u8; 6] = [0xFC, 0x80, 0x80, 0x80, 0x80, 0xAF];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(93)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_187.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_186 = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
                    t_186.p().raw()
                })),
            };
            let mut t_189: [u8; 2] = [0xC1, 0xBF];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(94)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_189.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_188 = [0xFFFD, 0xFFFD];
                    t_188.p().raw()
                })),
            };
            let mut t_191: [u8; 3] = [0xE0, 0x9F, 0xBF];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(95)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_191.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_190 = [0xFFFD, 0xFFFD, 0xFFFD];
                    t_190.p().raw()
                })),
            };
            let mut t_193: [u8; 4] = [0xF0, 0x8F, 0xBF, 0xBF];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(96)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_193.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_192 = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
                    t_192.p().raw()
                })),
            };
            let mut t_195: [u8; 5] = [0xF8, 0x87, 0xBF, 0xBF, 0xBF];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(97)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_195.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_194 = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
                    t_194.p().raw()
                })),
            };
            let mut t_197: [u8; 6] = [0xFC, 0x83, 0xBF, 0xBF, 0xBF, 0xBF];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(98)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_197.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_196 = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
                    t_196.p().raw()
                })),
            };
            let mut t_199: [u8; 2] = [0xC0, 0x80];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(99)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_199.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_198 = [0xFFFD, 0xFFFD];
                    t_198.p().raw()
                })),
            };
            let mut t_201: [u8; 3] = [0xE0, 0x80, 0x80];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(100)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_201.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_200 = [0xFFFD, 0xFFFD, 0xFFFD];
                    t_200.p().raw()
                })),
            };
            let mut t_203: [u8; 4] = [0xF0, 0x80, 0x80, 0x80];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(101)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_203.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_202 = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
                    t_202.p().raw()
                })),
            };
            let mut t_205: [u8; 5] = [0xF8, 0x80, 0x80, 0x80, 0x80];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(102)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_205.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_204 = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
                    t_204.p().raw()
                })),
            };
            let mut t_207: [u8; 6] = [0xFC, 0x80, 0x80, 0x80, 0x80, 0x80];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(103)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_207.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_206 = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
                    t_206.p().raw()
                })),
            };
            let mut t_209: [u8; 3] = [0xED, 0xA0, 0x80];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(104)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_209.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_208 = [0xFFFD, 0xFFFD, 0xFFFD];
                    t_208.p().raw()
                })),
            };
            let mut t_211: [u8; 3] = [0xED, 0xA0, 0x80];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(105)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_211.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_210 = [0xFFFD, 0xFFFD, 0xFFFD];
                    t_210.p().raw()
                })),
            };
            let mut t_213: [u8; 3] = [0xED, 0xAD, 0xBF];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(106)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_213.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_212 = [0xFFFD, 0xFFFD, 0xFFFD];
                    t_212.p().raw()
                })),
            };
            let mut t_215: [u8; 3] = [0xED, 0xAE, 0x80];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(107)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_215.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_214 = [0xFFFD, 0xFFFD, 0xFFFD];
                    t_214.p().raw()
                })),
            };
            let mut t_217: [u8; 3] = [0xED, 0xAF, 0xBF];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(108)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_217.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_216 = [0xFFFD, 0xFFFD, 0xFFFD];
                    t_216.p().raw()
                })),
            };
            let mut t_219: [u8; 3] = [0xED, 0xB0, 0x80];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(109)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_219.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_218 = [0xFFFD, 0xFFFD, 0xFFFD];
                    t_218.p().raw()
                })),
            };
            let mut t_221: [u8; 3] = [0xED, 0xBE, 0x80];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(110)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_221.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_220 = [0xFFFD, 0xFFFD, 0xFFFD];
                    t_220.p().raw()
                })),
            };
            let mut t_223: [u8; 3] = [0xED, 0xBF, 0xBF];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(111)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_223.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_222 = [0xFFFD, 0xFFFD, 0xFFFD];
                    t_222.p().raw()
                })),
            };
            let mut t_225: [u8; 6] = [0xED, 0xA0, 0x80, 0xED, 0xB0, 0x80];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(112)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_225.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_224 = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
                    t_224.p().raw()
                })),
            };
            let mut t_227: [u8; 6] = [0xED, 0xA0, 0x80, 0xED, 0xBF, 0xBF];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(113)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_227.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_226 = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
                    t_226.p().raw()
                })),
            };
            let mut t_229: [u8; 6] = [0xED, 0xAD, 0xBF, 0xED, 0xB0, 0x80];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(114)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_229.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_228 = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
                    t_228.p().raw()
                })),
            };
            let mut t_231: [u8; 6] = [0xED, 0xAD, 0xBF, 0xED, 0xBF, 0xBF];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(115)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_231.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_230 = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
                    t_230.p().raw()
                })),
            };
            let mut t_233: [u8; 6] = [0xED, 0xAE, 0x80, 0xED, 0xB0, 0x80];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(116)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_233.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_232 = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
                    t_232.p().raw()
                })),
            };
            let mut t_235: [u8; 6] = [0xED, 0xAE, 0x80, 0xED, 0xBF, 0xBF];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(117)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_235.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_234 = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
                    t_234.p().raw()
                })),
            };
            let mut t_237: [u8; 6] = [0xED, 0xAF, 0xBF, 0xED, 0xB0, 0x80];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(118)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_237.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_236 = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
                    t_236.p().raw()
                })),
            };
            let mut t_239: [u8; 6] = [0xED, 0xAF, 0xBF, 0xED, 0xBF, 0xBF];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(119)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_239.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_238 = [0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD, 0xFFFD];
                    t_238.p().raw()
                })),
            };
            let mut t_241: [u8; 2] = [0xED, 0xA0];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(120)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_241.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_240 = [0xFFFD, 0xFFFD];
                    t_240.p().raw()
                })),
            };
            let mut t_243: [u8; 2] = [0xED, 0xA0];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(121)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_243.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_242 = [0xFFFD, 0xFFFD];
                    t_242.p().raw()
                })),
            };
            let mut t_245: [u8; 2] = [0xED, 0xAD];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(122)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_245.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_244 = [0xFFFD, 0xFFFD];
                    t_244.p().raw()
                })),
            };
            let mut t_247: [u8; 2] = [0xED, 0xAE];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(123)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_247.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_246 = [0xFFFD, 0xFFFD];
                    t_246.p().raw()
                })),
            };
            let mut t_249: [u8; 2] = [0xED, 0xAF];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(124)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_249.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_248 = [0xFFFD, 0xFFFD];
                    t_248.p().raw()
                })),
            };
            let mut t_251: [u8; 2] = [0xED, 0xB0];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(125)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_251.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_250 = [0xFFFD, 0xFFFD];
                    t_250.p().raw()
                })),
            };
            let mut t_253: [u8; 2] = [0xED, 0xBE];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(126)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_253.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_252 = [0xFFFD, 0xFFFD];
                    t_252.p().raw()
                })),
            };
            let mut t_255: [u8; 2] = [0xED, 0xBF];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(127)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_255.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_254 = [0xFFFD, 0xFFFD];
                    t_254.p().raw()
                })),
            };
            let mut t_257: [u8; 3] = [0xEF, 0xBF, 0xBE];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(128)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_257.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_256 = [0xFFFE];
                    t_256.p().raw()
                })),
            };
            let mut t_259: [u8; 3] = [0xEF, 0xBF, 0xBF];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(129)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_259.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_258 = [0xFFFF];
                    t_258.p().raw()
                })),
            };
            let mut t_261: [u8; 96] = [
                0xEF, 0xB7, 0x90, 0xEF, 0xB7, 0x91, 0xEF, 0xB7, 0x92, 0xEF, 0xB7, 0x93, 0xEF, 0xB7, 0x94, 0xEF, 0xB7,
                0x95, 0xEF, 0xB7, 0x96, 0xEF, 0xB7, 0x97, 0xEF, 0xB7, 0x98, 0xEF, 0xB7, 0x99, 0xEF, 0xB7, 0x9A, 0xEF,
                0xB7, 0x9B, 0xEF, 0xB7, 0x9C, 0xEF, 0xB7, 0x9D, 0xEF, 0xB7, 0x9E, 0xEF, 0xB7, 0x9F, 0xEF, 0xB7, 0xA0,
                0xEF, 0xB7, 0xA1, 0xEF, 0xB7, 0xA2, 0xEF, 0xB7, 0xA3, 0xEF, 0xB7, 0xA4, 0xEF, 0xB7, 0xA5, 0xEF, 0xB7,
                0xA6, 0xEF, 0xB7, 0xA7, 0xEF, 0xB7, 0xA8, 0xEF, 0xB7, 0xA9, 0xEF, 0xB7, 0xAA, 0xEF, 0xB7, 0xAB, 0xEF,
                0xB7, 0xAC, 0xEF, 0xB7, 0xAD, 0xEF, 0xB7, 0xAE, 0xEF, 0xB7, 0xAF,
            ];
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(130)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(t_261.p().raw())),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of({
                    t_260 = [
                        0xFDD0, 0xFDD1, 0xFDD2, 0xFDD3, 0xFDD4, 0xFDD5, 0xFDD6, 0xFDD7, 0xFDD8, 0xFDD9, 0xFDDA, 0xFDDB,
                        0xFDDC, 0xFDDD, 0xFDDE, 0xFDDF, 0xFDE0, 0xFDE1, 0xFDE2, 0xFDE3, 0xFDE4, 0xFDE5, 0xFDE6, 0xFDE7,
                        0xFDE8, 0xFDE9, 0xFDEA, 0xFDEB, 0xFDEC, 0xFDED, 0xFDEE, 0xFDEF,
                    ];
                    t_260.p().raw()
                })),
            };
            *data
                .cast::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase>()
                .add(131)
                .m() = UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
                bytes: vector::from_initializer_list(initializer_list::<u8>::of(&[
                    0xF0, 0x9F, 0xBF, 0xBE, 0xF0, 0x9F, 0xBF, 0xBF, 0xF0, 0xAF, 0xBF, 0xBE, 0xF0, 0xAF, 0xBF, 0xBF,
                    0xF0, 0xBF, 0xBF, 0xBE, 0xF0, 0xBF, 0xBF, 0xBF, 0xF1, 0x8F, 0xBF, 0xBE, 0xF1, 0x8F, 0xBF, 0xBF,
                    0xF1, 0x9F, 0xBF, 0xBE, 0xF1, 0x9F, 0xBF, 0xBF, 0xF1, 0xAF, 0xBF, 0xBE, 0xF1, 0xAF, 0xBF, 0xBF,
                    0xF1, 0xBF, 0xBF, 0xBE, 0xF1, 0xBF, 0xBF, 0xBF, 0xF2, 0x8F, 0xBF, 0xBE, 0xF2, 0x8F, 0xBF, 0xBF,
                ])),
                unicode_expected: vector::from_initializer_list(initializer_list::<u32>::of(&[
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
            rt::fprintf(*stderr.p(), c"test: ".p(), rt::va!());
            for b in rt::values(test.bytes.begin_mut().__i, test.bytes.end_mut().__i) {
                rt::fprintf(*stderr.p(), c"%x ".p(), rt::va!(b as i32));
            }
            rt::fprintf(*stderr.p(), c"\n".p(), rt::va!());
            rt::scoped!(vector<u32, allocator<u32>>, output_normal = vector::<u32, allocator<u32>>::new());
            decode_normally(test.bytes.p(), output_normal.p());
            check_eq!(
                output_normal.size(),
                test.unicode_expected.size(),
                c"output_normal.size() == test.unicode_expected.size()"
            );
            for i in 0..output_normal.size() {
                check_eq!(
                    *output_normal.index_mut(i),
                    *test.unicode_expected.index_mut(i),
                    c"output_normal[i] == test.unicode_expected[i]"
                );
            }
            rt::scoped!(vector<u32, allocator<u32>>, output_incremental = vector::<u32, allocator<u32>>::new());
            decode_incrementally(test.bytes.p(), output_incremental.p());
            check_eq!(
                output_incremental.size(),
                test.unicode_expected.size(),
                c"output_incremental.size() == test.unicode_expected.size()"
            );
            for i in 0..output_incremental.size() {
                check_eq!(
                    *output_incremental.index_mut(i),
                    *test.unicode_expected.index_mut(i),
                    c"output_incremental[i] == test.unicode_expected[i]"
                );
            }
            rt::scoped!(vector<u32, allocator<u32>>, output_utf16 = vector::<u32, allocator<u32>>::new());
            decode_utf16(test.bytes.p(), output_utf16.p());
            check_eq!(
                output_utf16.size(),
                test.unicode_expected.size(),
                c"output_utf16.size() == test.unicode_expected.size()"
            );
            for i in 0..output_utf16.size() {
                check_eq!(
                    *output_utf16.index_mut(i),
                    *test.unicode_expected.index_mut(i),
                    c"output_utf16[i] == test.unicode_expected[i]"
                );
            }
        }
    }
}

pub static UNICODE_TEST_INCREMENTAL_UTF8_DECODING_VS_NON_INCREMENTAL_UTF8_DECODING_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_unicode_test_incremental_utf8_decoding_vs_non_incremental_utf8_decoding_test_test_info() {
    *UNICODE_TEST_INCREMENTAL_UTF8_DECODING_VS_NON_INCREMENTAL_UTF8_DECODING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"UnicodeTest".p(), rt::zeroed!(allocator<i8>))).0), c"IncrementalUTF8DecodingVsNonIncrementalUtf8Decoding".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/strings/unicode-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 189)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/strings/unicode-unittest.cc".p(), 189), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/strings/unicode-unittest.cc".p(), 189), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrUnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTest>(TestFactoryImpl::<UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTest>::new_unicode_test_incremental_utf8_decoding_vs_non_incremental_utf8_decoding_test())).0).release().cast())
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
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self {
            bytes: vector::new_copy(other.bytes.p()),
            unicode_expected: vector::new_copy(other.unicode_expected.p()),
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.unicode_expected.destroy();
        self.bytes.destroy();
    }
}

impl rt::Destroy for UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase) {
        UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestTestBodyTestCase::destroy(&*this)
    }
}

impl UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(UNICODE_TEST_INCREMENTAL_UTF8_DECODING_VS_NON_INCREMENTAL_UTF8_DECODING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: UnicodeTestIncrementalUTF8DecodingVsNonIncrementalUtf8DecodingTestVtable {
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
