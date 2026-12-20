// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/well-known-imports.cc, src/wasm/well-known-imports.h

use crate::lib::__atomic::atomic::__Cr___atomic_base_65f19;
use crate::lib::__atomic::memory_order::memory_order_relaxed;
use crate::lib::__memory::unique_ptr::unique_ptr_atomic_WellKnownImport_array;
use crate::opaque::UpdateResultTag;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::{base_Vector_02473, base_Vector_d161b};
use crate::src::copies::lib::__memory::unique_ptr::make_unique_atomic_WellKnownImport_array_0;

/// For debugging/tracing.
pub unsafe fn WellKnownImportName(wki: WellKnownImport) -> *const i8 {
    match wki {
        // Generic:
        well_known_import::kUninstantiated => return c"uninstantiated".as_ptr(),
        well_known_import::kGeneric => return c"generic".as_ptr(),
        well_known_import::kLinkError => return c"LinkError".as_ptr(),
        // DataView methods:
        well_known_import::kDataViewGetBigInt64 => return c"DataView.getBigInt64".as_ptr(),
        well_known_import::kDataViewGetBigUint64 => return c"DataView.getBigUint64".as_ptr(),
        well_known_import::kDataViewGetFloat32 => return c"DataView.getFloat32".as_ptr(),
        well_known_import::kDataViewGetFloat64 => return c"DataView.getFloat64".as_ptr(),
        well_known_import::kDataViewGetInt8 => return c"DataView.getInt8".as_ptr(),
        well_known_import::kDataViewGetInt16 => return c"DataView.getInt16".as_ptr(),
        well_known_import::kDataViewGetInt32 => return c"DataView.getInt32".as_ptr(),
        well_known_import::kDataViewGetUint8 => return c"DataView.getUint8".as_ptr(),
        well_known_import::kDataViewGetUint16 => return c"DataView.getUint16".as_ptr(),
        well_known_import::kDataViewGetUint32 => return c"DataView.getUint32".as_ptr(),
        well_known_import::kDataViewSetBigInt64 => return c"DataView.setBigInt64".as_ptr(),
        well_known_import::kDataViewSetBigUint64 => return c"DataView.setBigUint64".as_ptr(),
        well_known_import::kDataViewSetFloat32 => return c"DataView.setFloat32".as_ptr(),
        well_known_import::kDataViewSetFloat64 => return c"DataView.setFloat64".as_ptr(),
        well_known_import::kDataViewSetInt8 => return c"DataView.setInt8".as_ptr(),
        well_known_import::kDataViewSetInt16 => return c"DataView.setInt16".as_ptr(),
        well_known_import::kDataViewSetInt32 => return c"DataView.setInt32".as_ptr(),
        well_known_import::kDataViewSetUint8 => return c"DataView.setUint8".as_ptr(),
        well_known_import::kDataViewSetUint16 => return c"DataView.setUint16".as_ptr(),
        well_known_import::kDataViewSetUint32 => return c"DataView.setUint32".as_ptr(),
        well_known_import::kDataViewByteLength => return c"DataView.byteLength".as_ptr(),
        // Math functions.
        well_known_import::kMathF64Acos => return c"Math.acos".as_ptr(),
        well_known_import::kMathF64Asin => return c"Math.asin".as_ptr(),
        well_known_import::kMathF64Atan => return c"Math.atan".as_ptr(),
        well_known_import::kMathF64Atan2 => return c"Math.atan2".as_ptr(),
        well_known_import::kMathF64Cos => return c"Math.cos".as_ptr(),
        well_known_import::kMathF64Sin => return c"Math.sin".as_ptr(),
        well_known_import::kMathF64Tan => return c"Math.tan".as_ptr(),
        well_known_import::kMathF64Exp => return c"Math.exp".as_ptr(),
        well_known_import::kMathF64Log => return c"Math.log".as_ptr(),
        well_known_import::kMathF64Pow => return c"Math.pow".as_ptr(),
        well_known_import::kMathF64Sqrt => return c"Math.sqrt".as_ptr(),
        // String-related functions:
        well_known_import::kDoubleToString => return c"DoubleToString".as_ptr(),
        well_known_import::kIntToString => return c"IntToString".as_ptr(),
        well_known_import::kParseFloat => return c"ParseFloat".as_ptr(),
        well_known_import::kStringIndexOf | well_known_import::kStringIndexOfImported => {
            return c"String.indexOf".as_ptr();
        }
        well_known_import::kStringToLocaleLowerCaseStringref => return c"String.toLocaleLowerCase".as_ptr(),
        well_known_import::kStringToLowerCaseStringref | well_known_import::kStringToLowerCaseImported => {
            return c"String.toLowerCase".as_ptr();
        }
        // JS String Builtins:
        well_known_import::kStringCast | well_known_import::kStringCastShared => return c"js-string:cast".as_ptr(),
        well_known_import::kStringCharCodeAt | well_known_import::kStringCharCodeAtShared => {
            return c"js-string:charCodeAt".as_ptr();
        }
        well_known_import::kStringCodePointAt | well_known_import::kStringCodePointAtShared => {
            return c"js-string:codePointAt".as_ptr();
        }
        well_known_import::kStringCompare | well_known_import::kStringCompareShared => {
            return c"js-string:compare".as_ptr();
        }
        well_known_import::kStringConcat | well_known_import::kStringConcatShared => {
            return c"js-string:concat".as_ptr();
        }
        well_known_import::kStringEquals | well_known_import::kStringEqualsShared => {
            return c"js-string:equals".as_ptr();
        }
        well_known_import::kStringFromCharCode | well_known_import::kStringFromCharCodeShared => {
            return c"js-string:fromCharCode".as_ptr();
        }
        well_known_import::kStringFromCodePoint | well_known_import::kStringFromCodePointShared => {
            return c"js-string:fromCodePoint".as_ptr();
        }
        well_known_import::kStringFromUtf8Array | well_known_import::kStringFromUtf8ArrayShared => {
            return c"text-decoder:decodeStringFromUTF8Array".as_ptr();
        }
        well_known_import::kStringFromWtf16Array | well_known_import::kStringFromWtf16ArrayShared => {
            return c"js-string:fromCharCodeArray".as_ptr();
        }
        well_known_import::kStringIntoUtf8Array | well_known_import::kStringIntoUtf8ArrayShared => {
            return c"text-encoder:encodeStringIntoUTF8Array".as_ptr();
        }
        well_known_import::kStringToUtf8Array | well_known_import::kStringToUtf8ArrayShared => {
            return c"text-encoder:encodeStringToUTF8Array".as_ptr();
        }
        well_known_import::kStringLength | well_known_import::kStringLengthShared => {
            return c"js-string:length".as_ptr();
        }
        well_known_import::kStringMeasureUtf8 | well_known_import::kStringMeasureUtf8Shared => {
            return c"text-encoder:measureStringAsUTF8".as_ptr();
        }
        well_known_import::kStringSubstring | well_known_import::kStringSubstringShared => {
            return c"js-string:substring".as_ptr();
        }
        well_known_import::kStringTest | well_known_import::kStringTestShared => return c"js-string:test".as_ptr(),
        well_known_import::kStringToWtf16Array | well_known_import::kStringToWtf16ArrayShared => {
            return c"js-string:intoCharCodeArray".as_ptr();
        }
        // Custom Descriptors
        well_known_import::kConfigureAllPrototypes => return c"js-prototypes:configureAll".as_ptr(),
        // Fast API Call:
        well_known_import::kFastAPICall => return c"fast API call".as_ptr(),
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

impl WellKnownImportsList {
    /// Note: you probably want to be holding the associated NativeModule's
    /// {allocation_lock_} when calling this method.
    pub unsafe fn Update(this: *mut Self, entries: base_Vector_02473<u8>) -> StrongAlias<UpdateResultTag, bool> {
        for i in 0..entries.size() {
            let entry = *entries.op_index(i);
            let old = <__Cr___atomic_base_65f19<u8>>::__Cr_load_memory_order_const_a0a8f(
                (*this).statuses_.__Cr_op_index_usize_const_49957(i) as *const __Cr___atomic_base_65f19<u8>,
                memory_order_relaxed,
            );
            if old == well_known_import::kGeneric {
                continue;
            }
            if old == entry {
                continue;
            }
            if old == well_known_import::kUninstantiated {
                <__Cr___atomic_base_65f19<u8>>::store(
                    (*this).statuses_.__Cr_op_index_usize_const_49957(i) as *mut __Cr___atomic_base_65f19<u8>,
                    entry,
                    memory_order_relaxed,
                );
            } else {
                // To avoid having to clear Turbofan code multiple times, we give up
                // entirely once the first problem occurs.
                // This is a heuristic; we could also choose to make finer-grained
                // decisions and only set {statuses_[i] = kGeneric}. We expect that
                // this case won't ever happen for production modules, so guarding
                // against pathological cases seems more important than being lenient
                // towards almost-well-behaved modules.
                for j in 0..entries.size() {
                    if IsCompileTimeImport(<__Cr___atomic_base_65f19<u8>>::__Cr_load_memory_order_const_a0a8f(
                        (*this).statuses_.__Cr_op_index_usize_const_49957(j) as *const __Cr___atomic_base_65f19<u8>,
                        memory_order_relaxed,
                    )) {
                        // Since compile-time imports take precedence over provided imports,
                        // they cannot cause an invalidation of a well-known import and
                        // we can keep their status; and that is load-bearing so that
                        // instantiation knows which imports to provide "magically".
                        continue;
                    }
                    <__Cr___atomic_base_65f19<u8>>::store(
                        (*this).statuses_.__Cr_op_index_usize_const_49957(j) as *mut __Cr___atomic_base_65f19<u8>,
                        well_known_import::kGeneric,
                        memory_order_relaxed,
                    );
                }
                return Self::kFoundIncompatibility;
            }
        }
        Self::kOK
    }

    /// Intended for deserialization. Does not check consistency with code.
    pub unsafe fn Initialize_Vector_const_WellKnownImport(this: *mut Self, entries: base_Vector_d161b<u8>) {
        for i in 0..entries.size() {
            <__Cr___atomic_base_65f19<u8>>::store(
                (*this).statuses_.__Cr_op_index_usize_const_49957(i) as *mut __Cr___atomic_base_65f19<u8>,
                *entries.op_index(i),
                memory_order_relaxed,
            );
        }
    }
}

pub type WellKnownImport = u8;
pub mod well_known_import {
    /// Generic:
    pub const kUninstantiated: u8 = 0;
    pub const kGeneric: u8 = 1;
    pub const kLinkError: u8 = 2;
    ///
    /// Compile-time "builtin" imports:
    ///
    pub const kFirstCompileTimeImport: u8 = 3;
    /// JS String Builtins
    /// https://github.com/WebAssembly/js-string-builtins
    /// TODO(14179): Rename some of these to reflect the new import names.
    pub const kStringCast: u8 = kFirstCompileTimeImport;
    pub const kStringCastShared: u8 = kStringCast + 1;
    pub const kStringCharCodeAt: u8 = kStringCastShared + 1;
    pub const kStringCharCodeAtShared: u8 = kStringCharCodeAt + 1;
    pub const kStringCodePointAt: u8 = kStringCharCodeAtShared + 1;
    pub const kStringCodePointAtShared: u8 = kStringCodePointAt + 1;
    pub const kStringCompare: u8 = kStringCodePointAtShared + 1;
    pub const kStringCompareShared: u8 = kStringCompare + 1;
    pub const kStringConcat: u8 = kStringCompareShared + 1;
    pub const kStringConcatShared: u8 = kStringConcat + 1;
    pub const kStringEquals: u8 = kStringConcatShared + 1;
    pub const kStringEqualsShared: u8 = kStringEquals + 1;
    pub const kStringFromCharCode: u8 = kStringEqualsShared + 1;
    pub const kStringFromCharCodeShared: u8 = kStringFromCharCode + 1;
    pub const kStringFromCodePoint: u8 = kStringFromCharCodeShared + 1;
    pub const kStringFromCodePointShared: u8 = kStringFromCodePoint + 1;
    pub const kStringFromUtf8Array: u8 = kStringFromCodePointShared + 1;
    pub const kStringFromUtf8ArrayShared: u8 = kStringFromUtf8Array + 1;
    pub const kStringFromWtf16Array: u8 = kStringFromUtf8ArrayShared + 1;
    pub const kStringFromWtf16ArrayShared: u8 = kStringFromWtf16Array + 1;
    pub const kStringIntoUtf8Array: u8 = kStringFromWtf16ArrayShared + 1;
    pub const kStringIntoUtf8ArrayShared: u8 = kStringIntoUtf8Array + 1;
    pub const kStringLength: u8 = kStringIntoUtf8ArrayShared + 1;
    pub const kStringLengthShared: u8 = kStringLength + 1;
    pub const kStringMeasureUtf8: u8 = kStringLengthShared + 1;
    pub const kStringMeasureUtf8Shared: u8 = kStringMeasureUtf8 + 1;
    pub const kStringSubstring: u8 = kStringMeasureUtf8Shared + 1;
    pub const kStringSubstringShared: u8 = kStringSubstring + 1;
    pub const kStringTest: u8 = kStringSubstringShared + 1;
    pub const kStringTestShared: u8 = kStringTest + 1;
    pub const kStringToUtf8Array: u8 = kStringTestShared + 1;
    pub const kStringToUtf8ArrayShared: u8 = kStringToUtf8Array + 1;
    pub const kStringToWtf16Array: u8 = kStringToUtf8ArrayShared + 1;
    pub const kStringToWtf16ArrayShared: u8 = kStringToWtf16Array + 1;
    /// JS Prototypes setup (Custom Descriptors proposal)
    pub const kConfigureAllPrototypes: u8 = kStringToWtf16ArrayShared + 1;
    pub const kLastCompileTimeImport: u8 = kConfigureAllPrototypes;
    //
    // End of compile-time "builtin" imports.
    //

    /// DataView methods:
    pub const kDataViewGetBigInt64: u8 = kLastCompileTimeImport + 1;
    pub const kDataViewGetBigUint64: u8 = kDataViewGetBigInt64 + 1;
    pub const kDataViewGetFloat32: u8 = kDataViewGetBigUint64 + 1;
    pub const kDataViewGetFloat64: u8 = kDataViewGetFloat32 + 1;
    pub const kDataViewGetInt8: u8 = kDataViewGetFloat64 + 1;
    pub const kDataViewGetInt16: u8 = kDataViewGetInt8 + 1;
    pub const kDataViewGetInt32: u8 = kDataViewGetInt16 + 1;
    pub const kDataViewGetUint8: u8 = kDataViewGetInt32 + 1;
    pub const kDataViewGetUint16: u8 = kDataViewGetUint8 + 1;
    pub const kDataViewGetUint32: u8 = kDataViewGetUint16 + 1;
    pub const kDataViewSetBigInt64: u8 = kDataViewGetUint32 + 1;
    pub const kDataViewSetBigUint64: u8 = kDataViewSetBigInt64 + 1;
    pub const kDataViewSetFloat32: u8 = kDataViewSetBigUint64 + 1;
    pub const kDataViewSetFloat64: u8 = kDataViewSetFloat32 + 1;
    pub const kDataViewSetInt8: u8 = kDataViewSetFloat64 + 1;
    pub const kDataViewSetInt16: u8 = kDataViewSetInt8 + 1;
    pub const kDataViewSetInt32: u8 = kDataViewSetInt16 + 1;
    pub const kDataViewSetUint8: u8 = kDataViewSetInt32 + 1;
    pub const kDataViewSetUint16: u8 = kDataViewSetUint8 + 1;
    pub const kDataViewSetUint32: u8 = kDataViewSetUint16 + 1;
    pub const kDataViewByteLength: u8 = kDataViewSetUint32 + 1;
    /// Math functions.
    pub const kMathF64Acos: u8 = kDataViewByteLength + 1;
    pub const kMathF64Asin: u8 = kMathF64Acos + 1;
    pub const kMathF64Atan: u8 = kMathF64Asin + 1;
    pub const kMathF64Atan2: u8 = kMathF64Atan + 1;
    pub const kMathF64Cos: u8 = kMathF64Atan2 + 1;
    pub const kMathF64Sin: u8 = kMathF64Cos + 1;
    pub const kMathF64Tan: u8 = kMathF64Sin + 1;
    pub const kMathF64Exp: u8 = kMathF64Tan + 1;
    pub const kMathF64Log: u8 = kMathF64Exp + 1;
    pub const kMathF64Pow: u8 = kMathF64Log + 1;
    /// Used by dart2wasm. f64.sqrt is equivalent.
    pub const kMathF64Sqrt: u8 = kMathF64Pow + 1;
    /// String-related functions:
    pub const kDoubleToString: u8 = kMathF64Sqrt + 1;
    pub const kIntToString: u8 = kDoubleToString + 1;
    pub const kParseFloat: u8 = kIntToString + 1;
    pub const kStringIndexOf: u8 = kParseFloat + 1;
    pub const kStringIndexOfImported: u8 = kStringIndexOf + 1;
    pub const kStringToLocaleLowerCaseStringref: u8 = kStringIndexOfImported + 1;
    pub const kStringToLowerCaseStringref: u8 = kStringToLocaleLowerCaseStringref + 1;
    pub const kStringToLowerCaseImported: u8 = kStringToLowerCaseStringref + 1;
    /// Fast API calls:
    pub const kFastAPICall: u8 = kStringToLowerCaseImported + 1;
}

#[inline]
pub unsafe fn IsCompileTimeImport(wki: WellKnownImport) -> bool {
    let num = wki;
    let kFirst = well_known_import::kFirstCompileTimeImport;
    let kLast = well_known_import::kLastCompileTimeImport;
    kFirst <= num && num <= kLast
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WellKnownImportsList {
    /// Operations that need to ensure that they see a consistent view of
    /// {statuses_} for some period of time should use the associated
    /// NativeModule's {allocation_lock_} for that purpose (which they will
    /// likely need anyway, due to WellKnownImport statuses and published
    /// code objects needing to stay in sync).
    pub statuses_: unique_ptr_atomic_WellKnownImport_array,
}

impl WellKnownImportsList {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_atomic_WellKnownImport_array::__Cr_dtor_1d923(&raw mut (*this).statuses_);
    }

    pub const kFoundIncompatibility: StrongAlias<UpdateResultTag, bool> =
        StrongAlias::<UpdateResultTag, bool> { value_: false, _of: std::marker::PhantomData };

    pub const kOK: StrongAlias<UpdateResultTag, bool> =
        StrongAlias::<UpdateResultTag, bool> { value_: true, _of: std::marker::PhantomData };

    #[inline]
    pub unsafe fn new() -> Self { Self { statuses_: unique_ptr_atomic_WellKnownImport_array::__Cr_new_435_2f58f() } }

    /// Regular initialization. Allocates size-dependent internal data.
    #[inline]
    pub unsafe fn Initialize(this: *mut Self, size: i32) {
        const { assert!(well_known_import::kUninstantiated as i32 == 0) };
        unique_ptr_atomic_WellKnownImport_array::__Cr_op_assign_T_2ad63(
            &raw mut (*this).statuses_,
            &mut rt::scoped(make_unique_atomic_WellKnownImport_array_0(size as usize)).0,
        );
    }

    #[inline]
    pub unsafe fn get(self, index: i32) -> WellKnownImport {
        <__Cr___atomic_base_65f19<u8>>::__Cr_load_memory_order_const_a0a8f(
            self.statuses_.__Cr_op_index_usize_const_49957(index as usize) as *const __Cr___atomic_base_65f19<u8>,
            memory_order_relaxed,
        )
    }
}
