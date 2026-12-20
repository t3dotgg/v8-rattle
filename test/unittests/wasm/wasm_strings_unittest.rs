// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/wasm-strings-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{__Cr_unique_ptr_19bf_319bf, make_unique_T_712};
use crate::lib::string::basic_string;
use crate::src::base::logging::{CmpEQImpl_bool_bool, V8_Fatal};
use crate::src::strings::unicode::Utf16;
use crate::test_::common::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_Test;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;
use crate::third_party::utf8_decoder::generalized_utf8_decoder::{
    GeneralizedUtf8DfaDecoder, GeneralizedUtf8DfaDecoder_State,
};
use crate::third_party::utf8_decoder::utf8_decoder::{Utf8DfaDecoder, Utf8DfaDecoder_State};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Utf8Decoder {
    pub state: Utf8DfaDecoder_State,
    pub codepoint: u32,
}

impl Utf8Decoder {
    #[inline]
    pub unsafe fn new() -> Self { Self { state: Utf8DfaDecoder::kAccept, codepoint: 0 } }

    #[inline]
    pub unsafe fn Decode(this: *mut Self, byte: u8) {
        Utf8DfaDecoder::Decode(byte, &raw mut (*this).state, &raw mut (*this).codepoint);
    }

    #[inline]
    pub unsafe fn success(self) -> bool { self.state == Utf8DfaDecoder::kAccept }

    #[inline]
    pub unsafe fn failure(self) -> bool { self.state == Utf8DfaDecoder::kReject }

    #[inline]
    pub unsafe fn incomplete(self) -> bool { !self.success() && !self.failure() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneralizedUtf8Decoder {
    pub state: GeneralizedUtf8DfaDecoder_State,
    pub codepoint: u32,
}

impl GeneralizedUtf8Decoder {
    #[inline]
    pub unsafe fn new() -> Self { Self { state: GeneralizedUtf8DfaDecoder::kAccept, codepoint: 0 } }

    #[inline]
    pub unsafe fn Decode(this: *mut Self, byte: u8) {
        GeneralizedUtf8DfaDecoder::Decode(byte, &raw mut (*this).state, &raw mut (*this).codepoint);
    }

    #[inline]
    pub unsafe fn success(self) -> bool { self.state == GeneralizedUtf8DfaDecoder::kAccept }

    #[inline]
    pub unsafe fn failure(self) -> bool { self.state == GeneralizedUtf8DfaDecoder::kReject }

    #[inline]
    pub unsafe fn incomplete(self) -> bool { !self.success() && !self.failure() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DecodingOracle {
    pub utf8: Utf8Decoder,
    pub generalized_utf8: GeneralizedUtf8Decoder,
}

impl DecodingOracle {
    #[inline]
    pub unsafe fn new() -> Self { Self { utf8: Utf8Decoder::new(), generalized_utf8: GeneralizedUtf8Decoder::new() } }

    #[inline]
    pub unsafe fn Decode(this: *mut Self, byte: u8) {
        Utf8Decoder::Decode(&raw mut (*this).utf8, byte);
        GeneralizedUtf8Decoder::Decode(&raw mut (*this).generalized_utf8, byte);
    }

    #[inline]
    pub unsafe fn CheckSame(self) {
        let _cmp = CmpEQImpl_bool_bool(self.utf8.success(), self.generalized_utf8.success());
        rt::check!(_cmp, V8_Fatal, c"utf8.success() == generalized_utf8.success()");
        let _cmp = CmpEQImpl_bool_bool(self.utf8.failure(), self.generalized_utf8.failure());
        rt::check!(_cmp, V8_Fatal, c"utf8.failure() == generalized_utf8.failure()");
        if self.utf8.success() {
            rt::check!(
                self.utf8.codepoint == self.generalized_utf8.codepoint,
                V8_Fatal,
                c"utf8.codepoint == generalized_utf8.codepoint"
            );
        }
    }

    #[inline]
    pub unsafe fn success(self) -> bool {
        self.CheckSame();
        self.utf8.success()
    }

    #[inline]
    pub unsafe fn failure(self) -> bool {
        self.CheckSame();
        self.utf8.failure()
    }

    #[inline]
    pub unsafe fn incomplete(self) -> bool {
        self.CheckSame();
        self.utf8.incomplete()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStringsTest_GeneralizedUTF8Decode_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStringsTest_GeneralizedUTF8Decode_Test_vtable {
    pub destroy: unsafe fn(*mut WasmStringsTest_GeneralizedUTF8Decode_Test),
    pub delete: unsafe fn(*mut WasmStringsTest_GeneralizedUTF8Decode_Test),
    pub SetUp: unsafe fn(*mut WasmStringsTest_GeneralizedUTF8Decode_Test),
    pub TearDown: unsafe fn(*mut WasmStringsTest_GeneralizedUTF8Decode_Test),
    pub TestBody: unsafe fn(*mut WasmStringsTest_GeneralizedUTF8Decode_Test),
    pub Setup: unsafe fn(*mut WasmStringsTest_GeneralizedUTF8Decode_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmStringsTest_GeneralizedUTF8Decode_Test_VTABLE: rt::Const<(
    rt::VTable<WasmStringsTest_GeneralizedUTF8Decode_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmStringsTest_GeneralizedUTF8Decode_Test_vtable {
        destroy: WasmStringsTest_GeneralizedUTF8Decode_Test::dtor,
        delete: |p0| unsafe {
            WasmStringsTest_GeneralizedUTF8Decode_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmStringsTest_GeneralizedUTF8Decode_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmStringsTest_GeneralizedUTF8Decode_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        // Exhaustive check that the generalized UTF-8 decoder matches the strict
        // UTF-8 encoder, except for surrogates.  Each production should end the
        // decoders accepting or rejecting the production.
        let mut byte1: u32 = 0;
        while byte1 <= 0xFF {
            let mut decoder1 = DecodingOracle::new();
            DecodingOracle::Decode(&raw mut decoder1, byte1 as u8);
            if byte1 <= 0x7F {
                // First byte in [0x00, 0x7F]: one-byte.
                rt::check!(decoder1.success(), V8_Fatal, c"decoder1.success()");
            } else if byte1 <= 0xC1 {
                // First byte in [0x80, 0xC1]: invalid.
                rt::check!(decoder1.failure(), V8_Fatal, c"decoder1.failure()");
            } else if byte1 <= 0xDF {
                // First byte in [0xC2, 0xDF]: two-byte.
                rt::check!(decoder1.incomplete(), V8_Fatal, c"decoder1.incomplete()");
                // Second byte completes the sequence.  Only [0x80, 0xBF] is valid.
                let mut byte2: u32 = 0;
                while byte2 <= 0xFF {
                    let mut decoder2 = decoder1;
                    DecodingOracle::Decode(&raw mut decoder2, byte2 as u8);
                    if 0x80 <= byte2 && byte2 <= 0xBF {
                        rt::check!(decoder2.success(), V8_Fatal, c"decoder2.success()");
                    } else {
                        rt::check!(decoder2.failure(), V8_Fatal, c"decoder2.failure()");
                    }
                    byte2 = byte2.wrapping_add(1);
                }
            } else if byte1 <= 0xEF {
                // First byte in [0xE0, 0xEF]: three-byte sequence.
                rt::check!(decoder1.incomplete(), V8_Fatal, c"decoder1.incomplete()");
                let min = if byte1 == 0xE0 { 0xA0i32 } else { 0x80i32 } as u32;
                let mut byte2: u32 = 0;
                while byte2 <= 0xFF {
                    let mut decoder2 = decoder1;
                    DecodingOracle::Decode(&raw mut decoder2, byte2 as u8);
                    if min <= byte2 && byte2 <= 0xBF {
                        // Second byte in [min, 0xBF]: continuation.
                        let is_surrogate = byte1 == 0xED && byte2 >= 0xA0;
                        if is_surrogate {
                            // Here's where we expect the two decoders to differ: generalized
                            // UTF-8 will get a surrogate and strict UTF-8 errors.
                            rt::check!(decoder2.utf8.failure(), V8_Fatal, c"decoder2.utf8.failure()");
                            rt::check!(
                                decoder2.generalized_utf8.incomplete(),
                                V8_Fatal,
                                c"decoder2.generalized_utf8.incomplete()"
                            );
                        } else {
                            rt::check!(decoder2.incomplete(), V8_Fatal, c"decoder2.incomplete()");
                        }
                        // Third byte completes the sequence.  Only [0x80, 0xBF] is valid.
                        let mut byte3: u32 = 0;
                        while byte3 <= 0xFF {
                            let mut decoder3 = decoder2;
                            if is_surrogate {
                                GeneralizedUtf8Decoder::Decode(&raw mut decoder3.generalized_utf8, byte3 as u8);
                                if 0x80 <= byte3 && byte3 <= 0xBF {
                                    rt::check!(
                                        decoder3.generalized_utf8.success(),
                                        V8_Fatal,
                                        c"decoder3.generalized_utf8.success()"
                                    );
                                    let codepoint = decoder3.generalized_utf8.codepoint;
                                    rt::check!(Utf16::IsLeadSurrogate(codepoint as i32) || Utf16::IsTrailSurrogate(codepoint as i32), V8_Fatal, c"unibrow::Utf16::IsLeadSurrogate(codepoint) || unibrow::Utf16::IsTrailSurrogate(codepoint)");
                                } else {
                                    rt::check!(
                                        decoder3.generalized_utf8.failure(),
                                        V8_Fatal,
                                        c"decoder3.generalized_utf8.failure()"
                                    );
                                }
                            } else {
                                DecodingOracle::Decode(&raw mut decoder3, byte3 as u8);
                                if 0x80 <= byte3 && byte3 <= 0xBF {
                                    rt::check!(decoder3.success(), V8_Fatal, c"decoder3.success()");
                                } else {
                                    rt::check!(decoder3.failure(), V8_Fatal, c"decoder3.failure()");
                                }
                            }
                            byte3 = byte3.wrapping_add(1);
                        }
                    } else {
                        // Second byte not in range: failure.
                        rt::check!(decoder2.failure(), V8_Fatal, c"decoder2.failure()");
                    }
                    byte2 = byte2.wrapping_add(1);
                }
            } else if byte1 <= 0xF4 {
                // First byte in [0xF0, 0xF4]: four-byte sequence.
                rt::check!(decoder1.incomplete(), V8_Fatal, c"decoder1.incomplete()");
                let min = if byte1 == 0xF0 { 0x90i32 } else { 0x80i32 } as u32;
                let max = if byte1 == 0xF4 { 0x8Fi32 } else { 0xBFi32 } as u32;
                let mut byte2: u32 = 0;
                while byte2 <= 0xFF {
                    let mut decoder2 = decoder1;
                    DecodingOracle::Decode(&raw mut decoder2, byte2 as u8);
                    if min <= byte2 && byte2 <= max {
                        // Second byte in [min, max]: continuation.
                        rt::check!(decoder2.incomplete(), V8_Fatal, c"decoder2.incomplete()");
                        let mut byte3: u32 = 0;
                        while byte3 <= 0xFF {
                            let mut decoder3 = decoder2;
                            DecodingOracle::Decode(&raw mut decoder3, byte3 as u8);
                            if 0x80 <= byte3 && byte3 <= 0xBF {
                                // Third byte in [0x80, BF]: continuation.
                                rt::check!(decoder3.incomplete(), V8_Fatal, c"decoder3.incomplete()");
                                let mut byte4: u32 = 0;
                                while byte4 <= 0xFF {
                                    let mut decoder4 = decoder3;
                                    DecodingOracle::Decode(&raw mut decoder4, byte4 as u8);
                                    // Fourth byte4 completes the sequence.
                                    if 0x80 <= byte4 && byte4 <= 0xBF {
                                        rt::check!(decoder4.success(), V8_Fatal, c"decoder4.success()");
                                    } else {
                                        rt::check!(decoder4.failure(), V8_Fatal, c"decoder4.failure()");
                                    }
                                    byte4 = byte4.wrapping_add(1);
                                }
                            } else {
                                rt::check!(decoder3.failure(), V8_Fatal, c"decoder3.failure()");
                            }
                            byte3 = byte3.wrapping_add(1);
                        }
                    } else {
                        rt::check!(decoder2.failure(), V8_Fatal, c"decoder2.failure()");
                    }
                    byte2 = byte2.wrapping_add(1);
                }
            } else {
                // First byte in [0xF5, 0xFF]: failure.
                rt::check!(decoder1.failure(), V8_Fatal, c"decoder1.failure()");
            }
            byte1 = byte1.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const WasmStringsTest_GeneralizedUTF8Decode_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmStringsTest_GeneralizedUTF8Decode_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmStringsTest_GeneralizedUTF8Decode_Test_test_info_() {
    *WasmStringsTest_GeneralizedUTF8Decode_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_19bf_319bf);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmStringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GeneralizedUTF8Decode".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-strings-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    70,
                );
                t_2.live()
            },
            GetTypeId_Test(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-strings-unittest.cc".as_ptr(),
                70,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-strings-unittest.cc".as_ptr(),
                70,
            ),
            __Cr_unique_ptr_19bf_319bf::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmStringsTest_GeneralizedUTF8Decode_Test>>(
                    TestFactoryImpl::<WasmStringsTest_GeneralizedUTF8Decode_Test>::internal_new_ebf55(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmStringsTest_GeneralizedUTF8Decode_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}
