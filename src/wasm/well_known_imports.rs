// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/well-known-imports.cc, src/wasm/well-known-imports.h

use std::marker::PhantomData;
use crate::lib::atomic::{AtomicBaseFalse, AtomicWellKnownImport, MEMORY_ORDER_RELAXED, __cxx_atomic_base_impl};
use crate::lib::memory::{DefaultDeleteArray, UniquePtrArray, make_unique_with_n_2};
use crate::opaque::UpdateResultTag;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::Vector;
use rt::{Place as _, Ptr, Text as _};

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
    pub statuses: UniquePtrArray<DefaultDeleteArray<[AtomicWellKnownImport; 0]>, AtomicWellKnownImport>,
}

impl WellKnownImportsList {
    #[inline]
    pub unsafe fn destroy(&self) { self.statuses.destroy(); }

    pub const FOUND_INCOMPATIBILITY: StrongAlias<UpdateResultTag, bool> =
        StrongAlias::<UpdateResultTag, bool> { value: false, _of: PhantomData };

    pub const OK: StrongAlias<UpdateResultTag, bool> =
        StrongAlias::<UpdateResultTag, bool> { value: true, _of: PhantomData };

    #[inline]
    pub unsafe fn new() -> Self { Self { statuses: UniquePtrArray::new() } }

    /// Regular initialization. Allocates size-dependent internal data.
    #[inline]
    pub unsafe fn initialize(&self, size: i32) {
        const { assert!(WellKnownImport::Uninstantiated as i32 == 0) };
        self.statuses
            .assign_move(Ptr::to(&mut rt::scoped(make_unique_with_n_2::<AtomicWellKnownImport>(size as usize)).0));
    }

    #[inline]
    // DCHECK_LT(index, size);
    pub unsafe fn get(self, index: i32) -> WellKnownImport {
        AtomicBaseFalse::<WellKnownImport, __cxx_atomic_base_impl<WellKnownImport>>::load(
            &*self.statuses.index(index as usize),
            MEMORY_ORDER_RELAXED,
        )
    }
}

/// For debugging/tracing.
pub unsafe fn well_known_import_name(wki: WellKnownImport) -> Ptr<i8> {
    match wki {
        // Generic:
        WellKnownImport::Uninstantiated => c"uninstantiated".p(),
        WellKnownImport::Generic => c"generic".p(),
        WellKnownImport::LinkError => c"LinkError".p(),
        // DataView methods:
        WellKnownImport::DataViewGetBigInt64 => c"DataView.getBigInt64".p(),
        WellKnownImport::DataViewGetBigUint64 => c"DataView.getBigUint64".p(),
        WellKnownImport::DataViewGetFloat32 => c"DataView.getFloat32".p(),
        WellKnownImport::DataViewGetFloat64 => c"DataView.getFloat64".p(),
        WellKnownImport::DataViewGetInt8 => c"DataView.getInt8".p(),
        WellKnownImport::DataViewGetInt16 => c"DataView.getInt16".p(),
        WellKnownImport::DataViewGetInt32 => c"DataView.getInt32".p(),
        WellKnownImport::DataViewGetUint8 => c"DataView.getUint8".p(),
        WellKnownImport::DataViewGetUint16 => c"DataView.getUint16".p(),
        WellKnownImport::DataViewGetUint32 => c"DataView.getUint32".p(),
        WellKnownImport::DataViewSetBigInt64 => c"DataView.setBigInt64".p(),
        WellKnownImport::DataViewSetBigUint64 => c"DataView.setBigUint64".p(),
        WellKnownImport::DataViewSetFloat32 => c"DataView.setFloat32".p(),
        WellKnownImport::DataViewSetFloat64 => c"DataView.setFloat64".p(),
        WellKnownImport::DataViewSetInt8 => c"DataView.setInt8".p(),
        WellKnownImport::DataViewSetInt16 => c"DataView.setInt16".p(),
        WellKnownImport::DataViewSetInt32 => c"DataView.setInt32".p(),
        WellKnownImport::DataViewSetUint8 => c"DataView.setUint8".p(),
        WellKnownImport::DataViewSetUint16 => c"DataView.setUint16".p(),
        WellKnownImport::DataViewSetUint32 => c"DataView.setUint32".p(),
        WellKnownImport::DataViewByteLength => c"DataView.byteLength".p(),
        // Math functions.
        WellKnownImport::MathF64Acos => c"Math.acos".p(),
        WellKnownImport::MathF64Asin => c"Math.asin".p(),
        WellKnownImport::MathF64Atan => c"Math.atan".p(),
        WellKnownImport::MathF64Atan2 => c"Math.atan2".p(),
        WellKnownImport::MathF64Cos => c"Math.cos".p(),
        WellKnownImport::MathF64Sin => c"Math.sin".p(),
        WellKnownImport::MathF64Tan => c"Math.tan".p(),
        WellKnownImport::MathF64Exp => c"Math.exp".p(),
        WellKnownImport::MathF64Log => c"Math.log".p(),
        WellKnownImport::MathF64Pow => c"Math.pow".p(),
        WellKnownImport::MathF64Sqrt => c"Math.sqrt".p(),
        // String-related functions:
        WellKnownImport::DoubleToString => c"DoubleToString".p(),
        WellKnownImport::IntToString => c"IntToString".p(),
        WellKnownImport::ParseFloat => c"ParseFloat".p(),
        WellKnownImport::StringIndexOf | WellKnownImport::StringIndexOfImported => c"String.indexOf".p(),
        WellKnownImport::StringToLocaleLowerCaseStringref => c"String.toLocaleLowerCase".p(),
        WellKnownImport::StringToLowerCaseStringref | WellKnownImport::StringToLowerCaseImported => {
            c"String.toLowerCase".p()
        }
        // JS String Builtins:
        WellKnownImport::StringCast | WellKnownImport::StringCastShared => c"js-string:cast".p(),
        WellKnownImport::StringCharCodeAt | WellKnownImport::StringCharCodeAtShared => c"js-string:charCodeAt".p(),
        WellKnownImport::StringCodePointAt | WellKnownImport::StringCodePointAtShared => c"js-string:codePointAt".p(),
        WellKnownImport::StringCompare | WellKnownImport::StringCompareShared => c"js-string:compare".p(),
        WellKnownImport::StringConcat | WellKnownImport::StringConcatShared => c"js-string:concat".p(),
        WellKnownImport::StringEquals | WellKnownImport::StringEqualsShared => c"js-string:equals".p(),
        WellKnownImport::StringFromCharCode | WellKnownImport::StringFromCharCodeShared => {
            c"js-string:fromCharCode".p()
        }
        WellKnownImport::StringFromCodePoint | WellKnownImport::StringFromCodePointShared => {
            c"js-string:fromCodePoint".p()
        }
        WellKnownImport::StringFromUtf8Array | WellKnownImport::StringFromUtf8ArrayShared => {
            c"text-decoder:decodeStringFromUTF8Array".p()
        }
        WellKnownImport::StringFromWtf16Array | WellKnownImport::StringFromWtf16ArrayShared => {
            c"js-string:fromCharCodeArray".p()
        }
        WellKnownImport::StringIntoUtf8Array | WellKnownImport::StringIntoUtf8ArrayShared => {
            c"text-encoder:encodeStringIntoUTF8Array".p()
        }
        WellKnownImport::StringToUtf8Array | WellKnownImport::StringToUtf8ArrayShared => {
            c"text-encoder:encodeStringToUTF8Array".p()
        }
        WellKnownImport::StringLength | WellKnownImport::StringLengthShared => c"js-string:length".p(),
        WellKnownImport::StringMeasureUtf8 | WellKnownImport::StringMeasureUtf8Shared => {
            c"text-encoder:measureStringAsUTF8".p()
        }
        WellKnownImport::StringSubstring | WellKnownImport::StringSubstringShared => c"js-string:substring".p(),
        WellKnownImport::StringTest | WellKnownImport::StringTestShared => c"js-string:test".p(),
        WellKnownImport::StringToWtf16Array | WellKnownImport::StringToWtf16ArrayShared => {
            c"js-string:intoCharCodeArray".p()
        }
        // Custom Descriptors
        WellKnownImport::ConfigureAllPrototypes => c"js-prototypes:configureAll".p(),
        // Fast API Call:
        WellKnownImport::FastAPICall => c"fast API call".p(),
    }
}

impl WellKnownImportsList {
    /// Note: you probably want to be holding the associated NativeModule's
    /// {allocation_lock} when calling this method.
    pub unsafe fn update(&self, entries: Vector<WellKnownImport>) -> StrongAlias<UpdateResultTag, bool> {
        // DCHECK_EQ(entries.size(), static_cast<size_t>(size));
        for i in 0..entries.size() {
            let entry = *entries.index(i);
            rt::dcheck!(!matches!(entry, WellKnownImport::Uninstantiated));
            let old = AtomicBaseFalse::<WellKnownImport, __cxx_atomic_base_impl<WellKnownImport>>::load(
                &*self.statuses.index(i),
                MEMORY_ORDER_RELAXED,
            );
            if matches!(old, WellKnownImport::Generic) {
                continue;
            }
            if old == entry {
                continue;
            }
            if matches!(old, WellKnownImport::Uninstantiated) {
                AtomicBaseFalse::<WellKnownImport, __cxx_atomic_base_impl<WellKnownImport>>::store(
                    &*self.statuses.index(i),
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
                        AtomicBaseFalse::<WellKnownImport, __cxx_atomic_base_impl<WellKnownImport>>::load(
                            &*self.statuses.index(j),
                            MEMORY_ORDER_RELAXED,
                        ),
                    ) {
                        // Since compile-time imports take precedence over provided imports,
                        // they cannot cause an invalidation of a well-known import and
                        // we can keep their status; and that is load-bearing so that
                        // instantiation knows which imports to provide "magically".
                        rt::dcheck!(i != j);
                        continue;
                    }
                    AtomicBaseFalse::<WellKnownImport, __cxx_atomic_base_impl<WellKnownImport>>::store(
                        &*self.statuses.index(j),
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
    pub unsafe fn initialize_well_known_import(&self, entries: Vector<WellKnownImport>) {
        // DCHECK_EQ(entries.size(), static_cast<size_t>(size));
        for i in 0..entries.size() {
            // DCHECK_EQ(WellKnownImport::Uninstantiated, statuses[i].load(std::memory_order_relaxed));
            AtomicBaseFalse::<WellKnownImport, __cxx_atomic_base_impl<WellKnownImport>>::store(
                &*self.statuses.index(i),
                *entries.index(i),
                MEMORY_ORDER_RELAXED,
            );
        }
    }
}
