// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/well-known-imports.cc, src/wasm/well-known-imports.h

use crate::lib::atomic::{AtomicWellKnownImport, MEMORY_ORDER_RELAXED, __atomic_base, __cxx_atomic_base_impl};
use crate::lib::memory::UniquePtrArray_2;
use crate::opaque::UpdateResultTag;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::{ConstVector, Vector};
use crate::src::copies::lib::memory::make_unique_usize_well_known_import;

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum WellKnownImport {
    /// Generic:
    Uninstantiated,
    Generic,
    LinkError,
    /// JS String Builtins
    /// https://github.com/WebAssembly/js-string-builtins
    /// TODO(14179): Rename some of these to reflect the new import names.
    StringCast,
    StringCastShared,
    StringCharCodeAt,
    StringCharCodeAtShared,
    StringCodePointAt,
    StringCodePointAtShared,
    StringCompare,
    StringCompareShared,
    StringConcat,
    StringConcatShared,
    StringEquals,
    StringEqualsShared,
    StringFromCharCode,
    StringFromCharCodeShared,
    StringFromCodePoint,
    StringFromCodePointShared,
    StringFromUtf8Array,
    StringFromUtf8ArrayShared,
    StringFromWtf16Array,
    StringFromWtf16ArrayShared,
    StringIntoUtf8Array,
    StringIntoUtf8ArrayShared,
    StringLength,
    StringLengthShared,
    StringMeasureUtf8,
    StringMeasureUtf8Shared,
    StringSubstring,
    StringSubstringShared,
    StringTest,
    StringTestShared,
    StringToUtf8Array,
    StringToUtf8ArrayShared,
    StringToWtf16Array,
    StringToWtf16ArrayShared,
    /// JS Prototypes setup (Custom Descriptors proposal)
    ConfigureAllPrototypes,
    //
    // End of compile-time "builtin" imports.
    /// DataView methods:
    DataViewGetBigInt64,
    DataViewGetBigUint64,
    DataViewGetFloat32,
    DataViewGetFloat64,
    DataViewGetInt8,
    DataViewGetInt16,
    DataViewGetInt32,
    DataViewGetUint8,
    DataViewGetUint16,
    DataViewGetUint32,
    DataViewSetBigInt64,
    DataViewSetBigUint64,
    DataViewSetFloat32,
    DataViewSetFloat64,
    DataViewSetInt8,
    DataViewSetInt16,
    DataViewSetInt32,
    DataViewSetUint8,
    DataViewSetUint16,
    DataViewSetUint32,
    DataViewByteLength,
    /// Math functions.
    MathF64Acos,
    MathF64Asin,
    MathF64Atan,
    MathF64Atan2,
    MathF64Cos,
    MathF64Sin,
    MathF64Tan,
    MathF64Exp,
    MathF64Log,
    MathF64Pow,
    /// Used by dart2wasm. f64.sqrt is equivalent.
    MathF64Sqrt,
    /// String-related functions:
    DoubleToString,
    IntToString,
    ParseFloat,
    StringIndexOf,
    StringIndexOfImported,
    StringToLocaleLowerCaseStringref,
    StringToLowerCaseStringref,
    StringToLowerCaseImported,
    /// Fast API calls:
    FastAPICall,
}

impl WellKnownImport {
    ///
    /// Compile-time "builtin" imports:
    pub const FIRST_COMPILE_TIME_IMPORT: Self = Self::StringCast;

    pub const LAST_COMPILE_TIME_IMPORT: Self = Self::ConfigureAllPrototypes;
}

#[inline]
pub unsafe fn is_compile_time_import(wki: WellKnownImport) -> bool {
    let num = wki as u8;
    let first = WellKnownImport::FIRST_COMPILE_TIME_IMPORT as u8;
    let last = WellKnownImport::LAST_COMPILE_TIME_IMPORT as u8;
    first <= num && num <= last
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WellKnownImportsList {
    /// Operations that need to ensure that they see a consistent view of
    /// {statuses} for some period of time should use the associated
    /// NativeModule's {allocation_lock} for that purpose (which they will
    /// likely need anyway, due to WellKnownImport statuses and published
    /// code objects needing to stay in sync).
    pub statuses: UniquePtrArray_2<[AtomicWellKnownImport; 0], *mut AtomicWellKnownImport>,
}

impl WellKnownImportsList {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UniquePtrArray_2::<[AtomicWellKnownImport; 0], *mut AtomicWellKnownImport>::destroy(&raw mut (*this).statuses);
    }

    pub const FOUND_INCOMPATIBILITY: StrongAlias<UpdateResultTag, bool> =
        StrongAlias::<UpdateResultTag, bool> { value: false, _of: std::marker::PhantomData };

    pub const OK: StrongAlias<UpdateResultTag, bool> =
        StrongAlias::<UpdateResultTag, bool> { value: true, _of: std::marker::PhantomData };

    #[inline]
    pub unsafe fn new() -> Self {
        Self { statuses: UniquePtrArray_2::<[AtomicWellKnownImport; 0], *mut AtomicWellKnownImport>::new() }
    }

    /// Regular initialization. Allocates size-dependent internal data.
    #[inline]
    pub unsafe fn initialize(this: *mut Self, size: i32) {
        const { assert!(WellKnownImport::Uninstantiated as i32 == 0) };
        UniquePtrArray_2::<[AtomicWellKnownImport; 0], *mut AtomicWellKnownImport>::assign_move(
            &raw mut (*this).statuses,
            &mut rt::scoped(make_unique_usize_well_known_import(size as usize)).0,
        );
    }

    #[inline]
    pub unsafe fn get(self, index: i32) -> WellKnownImport {
        __atomic_base::<WellKnownImport, __cxx_atomic_base_impl<WellKnownImport>>::load(
            self.statuses.index(index as usize)
                as *const __atomic_base<WellKnownImport, __cxx_atomic_base_impl<WellKnownImport>>,
            MEMORY_ORDER_RELAXED,
        )
    }
}

/// For debugging/tracing.
pub unsafe fn well_known_import_name(wki: WellKnownImport) -> *const i8 {
    match wki {
        // Generic:
        WellKnownImport::Uninstantiated => c"uninstantiated".as_ptr(),
        WellKnownImport::Generic => c"generic".as_ptr(),
        WellKnownImport::LinkError => c"LinkError".as_ptr(),
        // DataView methods:
        WellKnownImport::DataViewGetBigInt64 => c"DataView.getBigInt64".as_ptr(),
        WellKnownImport::DataViewGetBigUint64 => c"DataView.getBigUint64".as_ptr(),
        WellKnownImport::DataViewGetFloat32 => c"DataView.getFloat32".as_ptr(),
        WellKnownImport::DataViewGetFloat64 => c"DataView.getFloat64".as_ptr(),
        WellKnownImport::DataViewGetInt8 => c"DataView.getInt8".as_ptr(),
        WellKnownImport::DataViewGetInt16 => c"DataView.getInt16".as_ptr(),
        WellKnownImport::DataViewGetInt32 => c"DataView.getInt32".as_ptr(),
        WellKnownImport::DataViewGetUint8 => c"DataView.getUint8".as_ptr(),
        WellKnownImport::DataViewGetUint16 => c"DataView.getUint16".as_ptr(),
        WellKnownImport::DataViewGetUint32 => c"DataView.getUint32".as_ptr(),
        WellKnownImport::DataViewSetBigInt64 => c"DataView.setBigInt64".as_ptr(),
        WellKnownImport::DataViewSetBigUint64 => c"DataView.setBigUint64".as_ptr(),
        WellKnownImport::DataViewSetFloat32 => c"DataView.setFloat32".as_ptr(),
        WellKnownImport::DataViewSetFloat64 => c"DataView.setFloat64".as_ptr(),
        WellKnownImport::DataViewSetInt8 => c"DataView.setInt8".as_ptr(),
        WellKnownImport::DataViewSetInt16 => c"DataView.setInt16".as_ptr(),
        WellKnownImport::DataViewSetInt32 => c"DataView.setInt32".as_ptr(),
        WellKnownImport::DataViewSetUint8 => c"DataView.setUint8".as_ptr(),
        WellKnownImport::DataViewSetUint16 => c"DataView.setUint16".as_ptr(),
        WellKnownImport::DataViewSetUint32 => c"DataView.setUint32".as_ptr(),
        WellKnownImport::DataViewByteLength => c"DataView.byteLength".as_ptr(),
        // Math functions.
        WellKnownImport::MathF64Acos => c"Math.acos".as_ptr(),
        WellKnownImport::MathF64Asin => c"Math.asin".as_ptr(),
        WellKnownImport::MathF64Atan => c"Math.atan".as_ptr(),
        WellKnownImport::MathF64Atan2 => c"Math.atan2".as_ptr(),
        WellKnownImport::MathF64Cos => c"Math.cos".as_ptr(),
        WellKnownImport::MathF64Sin => c"Math.sin".as_ptr(),
        WellKnownImport::MathF64Tan => c"Math.tan".as_ptr(),
        WellKnownImport::MathF64Exp => c"Math.exp".as_ptr(),
        WellKnownImport::MathF64Log => c"Math.log".as_ptr(),
        WellKnownImport::MathF64Pow => c"Math.pow".as_ptr(),
        WellKnownImport::MathF64Sqrt => c"Math.sqrt".as_ptr(),
        // String-related functions:
        WellKnownImport::DoubleToString => c"DoubleToString".as_ptr(),
        WellKnownImport::IntToString => c"IntToString".as_ptr(),
        WellKnownImport::ParseFloat => c"ParseFloat".as_ptr(),
        WellKnownImport::StringIndexOf | WellKnownImport::StringIndexOfImported => c"String.indexOf".as_ptr(),
        WellKnownImport::StringToLocaleLowerCaseStringref => c"String.toLocaleLowerCase".as_ptr(),
        WellKnownImport::StringToLowerCaseStringref | WellKnownImport::StringToLowerCaseImported => {
            c"String.toLowerCase".as_ptr()
        }
        // JS String Builtins:
        WellKnownImport::StringCast | WellKnownImport::StringCastShared => c"js-string:cast".as_ptr(),
        WellKnownImport::StringCharCodeAt | WellKnownImport::StringCharCodeAtShared => c"js-string:charCodeAt".as_ptr(),
        WellKnownImport::StringCodePointAt | WellKnownImport::StringCodePointAtShared => {
            c"js-string:codePointAt".as_ptr()
        }
        WellKnownImport::StringCompare | WellKnownImport::StringCompareShared => c"js-string:compare".as_ptr(),
        WellKnownImport::StringConcat | WellKnownImport::StringConcatShared => c"js-string:concat".as_ptr(),
        WellKnownImport::StringEquals | WellKnownImport::StringEqualsShared => c"js-string:equals".as_ptr(),
        WellKnownImport::StringFromCharCode | WellKnownImport::StringFromCharCodeShared => {
            c"js-string:fromCharCode".as_ptr()
        }
        WellKnownImport::StringFromCodePoint | WellKnownImport::StringFromCodePointShared => {
            c"js-string:fromCodePoint".as_ptr()
        }
        WellKnownImport::StringFromUtf8Array | WellKnownImport::StringFromUtf8ArrayShared => {
            c"text-decoder:decodeStringFromUTF8Array".as_ptr()
        }
        WellKnownImport::StringFromWtf16Array | WellKnownImport::StringFromWtf16ArrayShared => {
            c"js-string:fromCharCodeArray".as_ptr()
        }
        WellKnownImport::StringIntoUtf8Array | WellKnownImport::StringIntoUtf8ArrayShared => {
            c"text-encoder:encodeStringIntoUTF8Array".as_ptr()
        }
        WellKnownImport::StringToUtf8Array | WellKnownImport::StringToUtf8ArrayShared => {
            c"text-encoder:encodeStringToUTF8Array".as_ptr()
        }
        WellKnownImport::StringLength | WellKnownImport::StringLengthShared => c"js-string:length".as_ptr(),
        WellKnownImport::StringMeasureUtf8 | WellKnownImport::StringMeasureUtf8Shared => {
            c"text-encoder:measureStringAsUTF8".as_ptr()
        }
        WellKnownImport::StringSubstring | WellKnownImport::StringSubstringShared => c"js-string:substring".as_ptr(),
        WellKnownImport::StringTest | WellKnownImport::StringTestShared => c"js-string:test".as_ptr(),
        WellKnownImport::StringToWtf16Array | WellKnownImport::StringToWtf16ArrayShared => {
            c"js-string:intoCharCodeArray".as_ptr()
        }
        // Custom Descriptors
        WellKnownImport::ConfigureAllPrototypes => c"js-prototypes:configureAll".as_ptr(),
        // Fast API Call:
        WellKnownImport::FastAPICall => c"fast API call".as_ptr(),
    }
}

impl WellKnownImportsList {
    /// Note: you probably want to be holding the associated NativeModule's
    /// {allocation_lock} when calling this method.
    pub unsafe fn update(this: *mut Self, entries: Vector<WellKnownImport>) -> StrongAlias<UpdateResultTag, bool> {
        for i in 0..entries.size() {
            let entry = *entries.index(i);
            let old = __atomic_base::<WellKnownImport, __cxx_atomic_base_impl<WellKnownImport>>::load(
                (*this).statuses.index(i)
                    as *const __atomic_base<WellKnownImport, __cxx_atomic_base_impl<WellKnownImport>>,
                MEMORY_ORDER_RELAXED,
            );
            if matches!(old, WellKnownImport::Generic) {
                continue;
            }
            if old == entry {
                continue;
            }
            if matches!(old, WellKnownImport::Uninstantiated) {
                __atomic_base::<WellKnownImport, __cxx_atomic_base_impl<WellKnownImport>>::store(
                    (*this).statuses.index(i)
                        as *mut __atomic_base<WellKnownImport, __cxx_atomic_base_impl<WellKnownImport>>,
                    entry,
                    MEMORY_ORDER_RELAXED,
                );
            } else {
                // To avoid having to clear Turbofan code multiple times, we give up
                // entirely once the first problem occurs.
                // This is a heuristic; we could also choose to make finer-grained
                // decisions and only set {statuses[i] = kGeneric}. We expect that
                // this case won't ever happen for production modules, so guarding
                // against pathological cases seems more important than being lenient
                // towards almost-well-behaved modules.
                for j in 0..entries.size() {
                    if is_compile_time_import(
                        __atomic_base::<WellKnownImport, __cxx_atomic_base_impl<WellKnownImport>>::load(
                            (*this).statuses.index(j)
                                as *const __atomic_base<WellKnownImport, __cxx_atomic_base_impl<WellKnownImport>>,
                            MEMORY_ORDER_RELAXED,
                        ),
                    ) {
                        // Since compile-time imports take precedence over provided imports,
                        // they cannot cause an invalidation of a well-known import and
                        // we can keep their status; and that is load-bearing so that
                        // instantiation knows which imports to provide "magically".
                        continue;
                    }
                    __atomic_base::<WellKnownImport, __cxx_atomic_base_impl<WellKnownImport>>::store(
                        (*this).statuses.index(j)
                            as *mut __atomic_base<WellKnownImport, __cxx_atomic_base_impl<WellKnownImport>>,
                        WellKnownImport::Generic,
                        MEMORY_ORDER_RELAXED,
                    );
                }
                return Self::FOUND_INCOMPATIBILITY;
            }
        }
        Self::OK
    }

    /// Intended for deserialization. Does not check consistency with code.
    pub unsafe fn initialize_well_known_import(this: *mut Self, entries: ConstVector<WellKnownImport>) {
        for i in 0..entries.size() {
            __atomic_base::<WellKnownImport, __cxx_atomic_base_impl<WellKnownImport>>::store(
                (*this).statuses.index(i)
                    as *mut __atomic_base<WellKnownImport, __cxx_atomic_base_impl<WellKnownImport>>,
                *entries.index(i),
                MEMORY_ORDER_RELAXED,
            );
        }
    }
}
