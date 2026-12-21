// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/wasm-strings-unittest.cc

use std::ptr;
use crate::lib::memory::{UniquePtrWasmStringsTestGeneralizedUTF8DecodeTest, allocator, make_unique};
use crate::lib::string::string;
use crate::src::base::logging::{check, check_eq};
use crate::src::strings::unicode::Utf16;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl, get_type_id_test,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use crate::third_party::utf8_decoder::generalized_utf8_decoder::{
    GeneralizedUtf8DfaDecoder, GeneralizedUtf8DfaDecoderState,
};
use crate::third_party::utf8_decoder::utf8_decoder::{Utf8DfaDecoder, Utf8DfaDecoderState};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Utf8Decoder {
    pub state: Utf8DfaDecoderState,
    pub codepoint: u32,
}

impl Utf8Decoder {
    #[inline]
    pub unsafe fn new() -> Self { Self { state: Utf8DfaDecoder::ACCEPT, codepoint: 0 } }

    #[inline]
    pub unsafe fn decode(&self, byte: u8) {
        rt::dcheck!(!self.failure());
        Utf8DfaDecoder::decode(byte, self.state.p(), self.codepoint.p());
    }

    #[inline]
    pub unsafe fn success(self) -> bool { self.state == Utf8DfaDecoder::ACCEPT }

    #[inline]
    pub unsafe fn failure(self) -> bool { self.state == Utf8DfaDecoder::REJECT }

    #[inline]
    pub unsafe fn incomplete(self) -> bool { !self.success() && !self.failure() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneralizedUtf8Decoder {
    pub state: GeneralizedUtf8DfaDecoderState,
    pub codepoint: u32,
}

impl GeneralizedUtf8Decoder {
    #[inline]
    pub unsafe fn new() -> Self { Self { state: GeneralizedUtf8DfaDecoder::ACCEPT, codepoint: 0 } }

    #[inline]
    pub unsafe fn decode(&self, byte: u8) {
        rt::dcheck!(!self.failure());
        GeneralizedUtf8DfaDecoder::decode(byte, self.state.p(), self.codepoint.p());
    }

    #[inline]
    pub unsafe fn success(self) -> bool { self.state == GeneralizedUtf8DfaDecoder::ACCEPT }

    #[inline]
    pub unsafe fn failure(self) -> bool { self.state == GeneralizedUtf8DfaDecoder::REJECT }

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
    pub unsafe fn decode(&self, byte: u8) {
        self.utf8.decode(byte);
        self.generalized_utf8.decode(byte);
    }

    #[inline]
    pub unsafe fn check_same(self) {
        check_eq!(
            self.utf8.success(),
            self.generalized_utf8.success(),
            c"utf8.success() == generalized_utf8.success()"
        );
        check_eq!(
            self.utf8.failure(),
            self.generalized_utf8.failure(),
            c"utf8.failure() == generalized_utf8.failure()"
        );
        if self.utf8.success() {
            check!(
                self.utf8.codepoint == self.generalized_utf8.codepoint,
                c"utf8.codepoint == generalized_utf8.codepoint"
            );
        }
    }

    #[inline]
    pub unsafe fn success(self) -> bool {
        self.check_same();
        self.utf8.success()
    }

    #[inline]
    pub unsafe fn failure(self) -> bool {
        self.check_same();
        self.utf8.failure()
    }

    #[inline]
    pub unsafe fn incomplete(self) -> bool {
        self.check_same();
        self.utf8.incomplete()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStringsTestGeneralizedUTF8DecodeTest {
    pub base: Test,
}

rt::derives!(WasmStringsTestGeneralizedUTF8DecodeTest, base: Test);

impl WasmStringsTestGeneralizedUTF8DecodeTest {
    pub unsafe fn test_body(&self) {
        // Exhaustive check that the generalized UTF-8 decoder matches the strict
        // UTF-8 encoder, except for surrogates.  Each production should end the
        // decoders accepting or rejecting the production.
        let mut byte1: u32 = 0;
        while byte1 <= 0xFF {
            let decoder1 = DecodingOracle::new();
            decoder1.decode(byte1 as u8);
            if byte1 <= 0x7F {
                // First byte in [0x00, 0x7F]: one-byte.
                check!(decoder1.success(), c"decoder1.success()");
            } else if byte1 <= 0xC1 {
                // First byte in [0x80, 0xC1]: invalid.
                check!(decoder1.failure(), c"decoder1.failure()");
            } else if byte1 <= 0xDF {
                // First byte in [0xC2, 0xDF]: two-byte.
                check!(decoder1.incomplete(), c"decoder1.incomplete()");
                // Second byte completes the sequence.  Only [0x80, 0xBF] is valid.
                let mut byte2: u32 = 0;
                while byte2 <= 0xFF {
                    let decoder2 = decoder1;
                    decoder2.decode(byte2 as u8);
                    if 0x80 <= byte2 && byte2 <= 0xBF {
                        check!(decoder2.success(), c"decoder2.success()");
                    } else {
                        check!(decoder2.failure(), c"decoder2.failure()");
                    }
                    byte2 += 1;
                }
            } else if byte1 <= 0xEF {
                // First byte in [0xE0, 0xEF]: three-byte sequence.
                check!(decoder1.incomplete(), c"decoder1.incomplete()");
                let min = if byte1 == 0xE0 { 0xA0i32 } else { 0x80i32 } as u32;
                let mut byte2: u32 = 0;
                while byte2 <= 0xFF {
                    let decoder2 = decoder1;
                    decoder2.decode(byte2 as u8);
                    if min <= byte2 && byte2 <= 0xBF {
                        // Second byte in [min, 0xBF]: continuation.
                        let is_surrogate = byte1 == 0xED && byte2 >= 0xA0;
                        if is_surrogate {
                            // Here's where we expect the two decoders to differ: generalized
                            // UTF-8 will get a surrogate and strict UTF-8 errors.
                            check!(decoder2.utf8.failure(), c"decoder2.utf8.failure()");
                            check!(decoder2.generalized_utf8.incomplete(), c"decoder2.generalized_utf8.incomplete()");
                        } else {
                            check!(decoder2.incomplete(), c"decoder2.incomplete()");
                        }
                        // Third byte completes the sequence.  Only [0x80, 0xBF] is valid.
                        let mut byte3: u32 = 0;
                        while byte3 <= 0xFF {
                            let decoder3 = decoder2;
                            if is_surrogate {
                                decoder3.generalized_utf8.decode(byte3 as u8);
                                if 0x80 <= byte3 && byte3 <= 0xBF {
                                    check!(decoder3.generalized_utf8.success(), c"decoder3.generalized_utf8.success()");
                                    let codepoint = decoder3.generalized_utf8.codepoint;
                                    check!(Utf16::is_lead_surrogate(codepoint as i32) || Utf16::is_trail_surrogate(codepoint as i32), c"unibrow::Utf16::IsLeadSurrogate(codepoint) || unibrow::Utf16::IsTrailSurrogate(codepoint)");
                                } else {
                                    check!(decoder3.generalized_utf8.failure(), c"decoder3.generalized_utf8.failure()");
                                }
                            } else {
                                decoder3.decode(byte3 as u8);
                                if 0x80 <= byte3 && byte3 <= 0xBF {
                                    check!(decoder3.success(), c"decoder3.success()");
                                } else {
                                    check!(decoder3.failure(), c"decoder3.failure()");
                                }
                            }
                            byte3 += 1;
                        }
                    } else {
                        // Second byte not in range: failure.
                        check!(decoder2.failure(), c"decoder2.failure()");
                    }
                    byte2 += 1;
                }
            } else if byte1 <= 0xF4 {
                // First byte in [0xF0, 0xF4]: four-byte sequence.
                check!(decoder1.incomplete(), c"decoder1.incomplete()");
                let min = if byte1 == 0xF0 { 0x90i32 } else { 0x80i32 } as u32;
                let max = if byte1 == 0xF4 { 0x8Fi32 } else { 0xBFi32 } as u32;
                let mut byte2: u32 = 0;
                while byte2 <= 0xFF {
                    let decoder2 = decoder1;
                    decoder2.decode(byte2 as u8);
                    if min <= byte2 && byte2 <= max {
                        // Second byte in [min, max]: continuation.
                        check!(decoder2.incomplete(), c"decoder2.incomplete()");
                        let mut byte3: u32 = 0;
                        while byte3 <= 0xFF {
                            let decoder3 = decoder2;
                            decoder3.decode(byte3 as u8);
                            if 0x80 <= byte3 && byte3 <= 0xBF {
                                // Third byte in [0x80, BF]: continuation.
                                check!(decoder3.incomplete(), c"decoder3.incomplete()");
                                let mut byte4: u32 = 0;
                                while byte4 <= 0xFF {
                                    let decoder4 = decoder3;
                                    decoder4.decode(byte4 as u8);
                                    // Fourth byte4 completes the sequence.
                                    if 0x80 <= byte4 && byte4 <= 0xBF {
                                        check!(decoder4.success(), c"decoder4.success()");
                                    } else {
                                        check!(decoder4.failure(), c"decoder4.failure()");
                                    }
                                    byte4 += 1;
                                }
                            } else {
                                check!(decoder3.failure(), c"decoder3.failure()");
                            }
                            byte3 += 1;
                        }
                    } else {
                        check!(decoder2.failure(), c"decoder2.failure()");
                    }
                    byte2 += 1;
                }
            } else {
                // First byte in [0xF5, 0xFF]: failure.
                check!(decoder1.failure(), c"decoder1.failure()");
            }
            byte1 += 1;
        }
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmStringsTest".p(), rt::zeroed!(allocator<i8>))).0), c"GeneralizedUTF8Decode".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-strings-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 70)).0), get_type_id_test(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-strings-unittest.cc".p(), 70), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-strings-unittest.cc".p(), 70), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmStringsTestGeneralizedUTF8DecodeTest>(TestFactoryImpl::<WasmStringsTestGeneralizedUTF8DecodeTest>::new_wasm_strings_test_generalized_utf8_decode_test())).0).release().cast())
    };
}

impl WasmStringsTestGeneralizedUTF8DecodeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WASM_STRINGS_TEST_GENERALIZED_UTF8_DECODE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStringsTestGeneralizedUTF8DecodeTestVtable {
    pub destroy: unsafe fn(*mut WasmStringsTestGeneralizedUTF8DecodeTest),
    pub delete: unsafe fn(*mut WasmStringsTestGeneralizedUTF8DecodeTest),
    pub set_up: unsafe fn(*mut WasmStringsTestGeneralizedUTF8DecodeTest),
    pub tear_down: unsafe fn(*mut WasmStringsTestGeneralizedUTF8DecodeTest),
    pub test_body: unsafe fn(*mut WasmStringsTestGeneralizedUTF8DecodeTest),
    pub setup: unsafe fn(*mut WasmStringsTestGeneralizedUTF8DecodeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_STRINGS_TEST_GENERALIZED_UTF8_DECODE_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmStringsTestGeneralizedUTF8DecodeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WasmStringsTestGeneralizedUTF8DecodeTestVtable {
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
