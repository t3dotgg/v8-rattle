// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/sandbox/external-pointer-inl.h, src/sandbox/external-pointer.h

use crate::include::v8_internal::{
    ExternalPointerTag, kAccessorInfoGetterTag, kAccessorInfoSetterTag, kApiAbortScriptExecutionCallbackTag,
    kApiAccessCheckCallbackTag, kApiIndexedPropertyDefinerCallbackTag, kApiIndexedPropertyDeleterCallbackTag,
    kApiIndexedPropertyDescriptorCallbackTag, kApiIndexedPropertyEnumeratorCallbackTag,
    kApiIndexedPropertyGetterCallbackTag, kApiIndexedPropertyIndexOfCallbackTag, kApiIndexedPropertyQueryCallbackTag,
    kApiIndexedPropertySetterCallbackTag, kApiNamedPropertyDefinerCallbackTag, kApiNamedPropertyDeleterCallbackTag,
    kApiNamedPropertyDescriptorCallbackTag, kApiNamedPropertyEnumeratorCallbackTag, kApiNamedPropertyGetterCallbackTag,
    kApiNamedPropertySetterCallbackTag, kApiTemporalHostSystemUTCEpochNanosecondsCallbackTag, kCFunctionTag,
    kIcuBreakIteratorTag, kIcuCollatorTag, kIcuDateIntervalFormatTag, kIcuListFormatterTag, kIcuLocaleTag,
    kIcuLocalizedNumberFormatterTag, kIcuRelativeDateTimeFormatterTag, kIcuSimpleDateFormatTag, kMessageListenerTag,
    kMicrotaskCallbackDataTag, kMicrotaskCallbackTag, kNullAddress, kSyntheticModuleTag,
    kWasmFutexManagedObjectWaitListTag,
};
use crate::src::base::atomic_utils::AsAtomic32;
use crate::src::codegen::external_reference::{ExternalReference, ExternalReference_Type};
use crate::src::copies::base::macros::bit_cast_u32_i8_array;
use crate::src::copies::include::v8_internal::ExternalPointerTagRange;
use crate::src::sandbox::external_pointer_table::ExternalPointerTable;
use crate::src::sandbox::isolate::IsolateForSandbox;

impl ExternalPointerMember_1_1 {
    #[inline]
    pub unsafe fn Init_1(this: *mut Self, host_address: usize, isolate: IsolateForSandbox, value: usize) {
        InitExternalPointerField_1(host_address, &raw mut (*this).storage_ as *mut i8 as usize, isolate, value);
    }
}

impl ExternalPointerMember_77_95 {
    #[inline]
    pub unsafe fn Init_79(this: *mut Self, host_address: usize, isolate: IsolateForSandbox, value: usize) {
        InitExternalPointerField_79(host_address, &raw mut (*this).storage_ as *mut i8 as usize, isolate, value);
    }

    #[inline]
    pub unsafe fn Init_78(this: *mut Self, host_address: usize, isolate: IsolateForSandbox, value: usize) {
        InitExternalPointerField_78(host_address, &raw mut (*this).storage_ as *mut i8 as usize, isolate, value);
    }

    #[inline]
    pub unsafe fn Init_80(this: *mut Self, host_address: usize, isolate: IsolateForSandbox, value: usize) {
        InitExternalPointerField_80(host_address, &raw mut (*this).storage_ as *mut i8 as usize, isolate, value);
    }

    #[inline]
    pub unsafe fn Init_81(this: *mut Self, host_address: usize, isolate: IsolateForSandbox, value: usize) {
        InitExternalPointerField_81(host_address, &raw mut (*this).storage_ as *mut i8 as usize, isolate, value);
    }

    #[inline]
    pub unsafe fn Init_88(this: *mut Self, host_address: usize, isolate: IsolateForSandbox, value: usize) {
        InitExternalPointerField_88(host_address, &raw mut (*this).storage_ as *mut i8 as usize, isolate, value);
    }

    #[inline]
    pub unsafe fn Init_95(this: *mut Self, host_address: usize, isolate: IsolateForSandbox, value: usize) {
        InitExternalPointerField_95(host_address, &raw mut (*this).storage_ as *mut i8 as usize, isolate, value);
    }

    #[inline]
    pub unsafe fn Init_92(this: *mut Self, host_address: usize, isolate: IsolateForSandbox, value: usize) {
        InitExternalPointerField_92(host_address, &raw mut (*this).storage_ as *mut i8 as usize, isolate, value);
    }

    #[inline]
    pub unsafe fn Init_89(this: *mut Self, host_address: usize, isolate: IsolateForSandbox, value: usize) {
        InitExternalPointerField_89(host_address, &raw mut (*this).storage_ as *mut i8 as usize, isolate, value);
    }

    #[inline]
    pub unsafe fn Init_90(this: *mut Self, host_address: usize, isolate: IsolateForSandbox, value: usize) {
        InitExternalPointerField_90(host_address, &raw mut (*this).storage_ as *mut i8 as usize, isolate, value);
    }

    #[inline]
    pub unsafe fn Init_94(this: *mut Self, host_address: usize, isolate: IsolateForSandbox, value: usize) {
        InitExternalPointerField_94(host_address, &raw mut (*this).storage_ as *mut i8 as usize, isolate, value);
    }

    #[inline]
    pub unsafe fn Init_93(this: *mut Self, host_address: usize, isolate: IsolateForSandbox, value: usize) {
        InitExternalPointerField_93(host_address, &raw mut (*this).storage_ as *mut i8 as usize, isolate, value);
    }

    #[inline]
    pub unsafe fn Init_91(this: *mut Self, host_address: usize, isolate: IsolateForSandbox, value: usize) {
        InitExternalPointerField_91(host_address, &raw mut (*this).storage_ as *mut i8 as usize, isolate, value);
    }

    #[inline]
    pub unsafe fn Init_85(this: *mut Self, host_address: usize, isolate: IsolateForSandbox, value: usize) {
        InitExternalPointerField_85(host_address, &raw mut (*this).storage_ as *mut i8 as usize, isolate, value);
    }

    #[inline]
    pub unsafe fn Init_84(this: *mut Self, host_address: usize, isolate: IsolateForSandbox, value: usize) {
        InitExternalPointerField_84(host_address, &raw mut (*this).storage_ as *mut i8 as usize, isolate, value);
    }

    #[inline]
    pub unsafe fn Init_83(this: *mut Self, host_address: usize, isolate: IsolateForSandbox, value: usize) {
        InitExternalPointerField_83(host_address, &raw mut (*this).storage_ as *mut i8 as usize, isolate, value);
    }

    #[inline]
    pub unsafe fn Init_82(this: *mut Self, host_address: usize, isolate: IsolateForSandbox, value: usize) {
        InitExternalPointerField_82(host_address, &raw mut (*this).storage_ as *mut i8 as usize, isolate, value);
    }

    #[inline]
    pub unsafe fn Init_87(this: *mut Self, host_address: usize, isolate: IsolateForSandbox, value: usize) {
        InitExternalPointerField_87(host_address, &raw mut (*this).storage_ as *mut i8 as usize, isolate, value);
    }
}

impl ExternalPointerMember_58_58 {
    #[inline]
    pub unsafe fn Init(this: *mut Self, host_address: usize, isolate: IsolateForSandbox, value: usize) {
        InitExternalPointerField_58(
            host_address,
            &raw mut (*this).storage_ as *mut i8 as usize,
            isolate,
            Self::RedirectValue(isolate, value),
        );
    }
}

impl ExternalPointerMember_77_95 {
    #[inline]
    pub unsafe fn load_78_78(this: *const Self, isolate: IsolateForSandbox) -> usize {
        ReadExternalPointerField_78_78(&raw const (*this).storage_ as *const i8 as usize, isolate)
    }

    #[inline]
    pub unsafe fn load_79_79(this: *const Self, isolate: IsolateForSandbox) -> usize {
        ReadExternalPointerField_79_79(&raw const (*this).storage_ as *const i8 as usize, isolate)
    }

    #[inline]
    pub unsafe fn load_80_80(this: *const Self, isolate: IsolateForSandbox) -> usize {
        ReadExternalPointerField_80_80(&raw const (*this).storage_ as *const i8 as usize, isolate)
    }

    #[inline]
    pub unsafe fn load_81_81(this: *const Self, isolate: IsolateForSandbox) -> usize {
        ReadExternalPointerField_81_81(&raw const (*this).storage_ as *const i8 as usize, isolate)
    }

    #[inline]
    pub unsafe fn load_82_82(this: *const Self, isolate: IsolateForSandbox) -> usize {
        ReadExternalPointerField_82_82(&raw const (*this).storage_ as *const i8 as usize, isolate)
    }

    #[inline]
    pub unsafe fn load_83_83(this: *const Self, isolate: IsolateForSandbox) -> usize {
        ReadExternalPointerField_83_83(&raw const (*this).storage_ as *const i8 as usize, isolate)
    }

    #[inline]
    pub unsafe fn load_84_84(this: *const Self, isolate: IsolateForSandbox) -> usize {
        ReadExternalPointerField_84_84(&raw const (*this).storage_ as *const i8 as usize, isolate)
    }

    #[inline]
    pub unsafe fn load_85_85(this: *const Self, isolate: IsolateForSandbox) -> usize {
        ReadExternalPointerField_85_85(&raw const (*this).storage_ as *const i8 as usize, isolate)
    }

    #[inline]
    pub unsafe fn load_87_87(this: *const Self, isolate: IsolateForSandbox) -> usize {
        ReadExternalPointerField_87_87(&raw const (*this).storage_ as *const i8 as usize, isolate)
    }

    #[inline]
    pub unsafe fn load_88_88(this: *const Self, isolate: IsolateForSandbox) -> usize {
        ReadExternalPointerField_88_88(&raw const (*this).storage_ as *const i8 as usize, isolate)
    }

    #[inline]
    pub unsafe fn load_89_89(this: *const Self, isolate: IsolateForSandbox) -> usize {
        ReadExternalPointerField_89_89(&raw const (*this).storage_ as *const i8 as usize, isolate)
    }

    #[inline]
    pub unsafe fn load_90_90(this: *const Self, isolate: IsolateForSandbox) -> usize {
        ReadExternalPointerField_90_90(&raw const (*this).storage_ as *const i8 as usize, isolate)
    }

    #[inline]
    pub unsafe fn load_91_91(this: *const Self, isolate: IsolateForSandbox) -> usize {
        ReadExternalPointerField_91_91(&raw const (*this).storage_ as *const i8 as usize, isolate)
    }

    #[inline]
    pub unsafe fn load_92_92(this: *const Self, isolate: IsolateForSandbox) -> usize {
        ReadExternalPointerField_92_92(&raw const (*this).storage_ as *const i8 as usize, isolate)
    }

    #[inline]
    pub unsafe fn load_93_93(this: *const Self, isolate: IsolateForSandbox) -> usize {
        ReadExternalPointerField_93_93(&raw const (*this).storage_ as *const i8 as usize, isolate)
    }

    #[inline]
    pub unsafe fn load_94_94(this: *const Self, isolate: IsolateForSandbox) -> usize {
        ReadExternalPointerField_94_94(&raw const (*this).storage_ as *const i8 as usize, isolate)
    }

    #[inline]
    pub unsafe fn load_95_95(this: *const Self, isolate: IsolateForSandbox) -> usize {
        ReadExternalPointerField_95_95(&raw const (*this).storage_ as *const i8 as usize, isolate)
    }
}

impl ExternalPointerMember_58_58 {
    #[inline]
    pub unsafe fn load(this: *const Self, isolate: IsolateForSandbox) -> usize {
        let value = Self::load_raw(this, isolate);
        if value == kNullAddress {
            return kNullAddress;
        }
        ExternalReference::UnwrapRedirection(value)
    }
}

impl ExternalPointerMember_1_1 {
    #[inline]
    pub unsafe fn store_1(this: *mut Self, isolate: IsolateForSandbox, value: usize) {
        WriteExternalPointerField_1(&raw mut (*this).storage_ as *mut i8 as usize, isolate, value);
    }
}

impl ExternalPointerMember_58_58 {
    #[inline]
    pub unsafe fn store(this: *mut Self, isolate: IsolateForSandbox, value: usize) {
        Self::store_raw(this, isolate, Self::RedirectValue(isolate, value));
    }

    #[inline]
    pub unsafe fn load_raw(this: *const Self, isolate: IsolateForSandbox) -> usize {
        ReadExternalPointerField_58_58(&raw const (*this).storage_ as *const i8 as usize, isolate)
    }

    #[inline]
    pub unsafe fn store_raw(this: *mut Self, isolate: IsolateForSandbox, value: usize) {
        WriteExternalPointerField_58(&raw mut (*this).storage_ as *mut i8 as usize, isolate, value);
    }
}

impl ExternalPointerMember_77_95 {
    #[inline]
    pub unsafe fn load_encoded(this: *const Self) -> u32 { bit_cast_u32_i8_array(&raw const (*this).storage_) }
}

impl ExternalPointerMember_58_58 {
    #[inline]
    pub unsafe fn RemoveCallbackRedirectionForSerialization(this: *mut Self, isolate: IsolateForSandbox) {
        Self::store_raw(this, isolate, Self::load(this, isolate));
    }

    #[inline]
    pub unsafe fn RestoreCallbackRedirectionAfterDeserialization(this: *mut Self, isolate: IsolateForSandbox) {
        Self::store(this, isolate, Self::load_raw(this, isolate));
    }

    #[inline]
    pub unsafe fn RedirectValue(isolate: IsolateForSandbox, value: usize) -> usize {
        if value == kNullAddress {
            return kNullAddress;
        }
        ExternalReference::Redirect(value, Self::kRedirectionType)
    }
}

#[inline(always)]
pub unsafe fn InitExternalPointerField_59(
    host_address: usize,
    field_address: usize,
    mut isolate: IsolateForSandbox,
    value: usize,
) -> u32 {
    let table: *mut ExternalPointerTable =
        IsolateForSandbox::GetExternalPointerTableFor(&raw mut isolate, ExternalPointerTagRange::new(59));
    let handle = ExternalPointerTable::AllocateAndInitializeEntry(
        table,
        IsolateForSandbox::GetExternalPointerTableSpaceFor(
            &raw mut isolate,
            ExternalPointerTagRange::new(59),
            host_address,
        ),
        value,
        59,
    );
    // Use a Release_Store to ensure that the store of the pointer into the
    // table is not reordered after the store of the handle. Otherwise, other
    // threads may access an uninitialized table entry and crash.
    let location = field_address as *mut u32;
    AsAtomic32::Release_Store_u32(location, handle);
    handle
}

#[inline(always)]
pub unsafe fn InitExternalPointerField_60(
    host_address: usize,
    field_address: usize,
    mut isolate: IsolateForSandbox,
    value: usize,
) -> u32 {
    let table: *mut ExternalPointerTable =
        IsolateForSandbox::GetExternalPointerTableFor(&raw mut isolate, ExternalPointerTagRange::new(60));
    let handle = ExternalPointerTable::AllocateAndInitializeEntry(
        table,
        IsolateForSandbox::GetExternalPointerTableSpaceFor(
            &raw mut isolate,
            ExternalPointerTagRange::new(60),
            host_address,
        ),
        value,
        60,
    );
    // Use a Release_Store to ensure that the store of the pointer into the
    // table is not reordered after the store of the handle. Otherwise, other
    // threads may access an uninitialized table entry and crash.
    let location = field_address as *mut u32;
    AsAtomic32::Release_Store_u32(location, handle);
    handle
}

#[inline(always)]
pub unsafe fn InitExternalPointerField_79(
    host_address: usize,
    field_address: usize,
    mut isolate: IsolateForSandbox,
    value: usize,
) -> u32 {
    let table: *mut ExternalPointerTable =
        IsolateForSandbox::GetExternalPointerTableFor(&raw mut isolate, ExternalPointerTagRange::new(79));
    let handle = ExternalPointerTable::AllocateAndInitializeEntry(
        table,
        IsolateForSandbox::GetExternalPointerTableSpaceFor(
            &raw mut isolate,
            ExternalPointerTagRange::new(79),
            host_address,
        ),
        value,
        79,
    );
    // Use a Release_Store to ensure that the store of the pointer into the
    // table is not reordered after the store of the handle. Otherwise, other
    // threads may access an uninitialized table entry and crash.
    let location = field_address as *mut u32;
    AsAtomic32::Release_Store_u32(location, handle);
    handle
}

#[inline(always)]
pub unsafe fn InitExternalPointerField_78(
    host_address: usize,
    field_address: usize,
    mut isolate: IsolateForSandbox,
    value: usize,
) -> u32 {
    let table: *mut ExternalPointerTable =
        IsolateForSandbox::GetExternalPointerTableFor(&raw mut isolate, ExternalPointerTagRange::new(78));
    let handle = ExternalPointerTable::AllocateAndInitializeEntry(
        table,
        IsolateForSandbox::GetExternalPointerTableSpaceFor(
            &raw mut isolate,
            ExternalPointerTagRange::new(78),
            host_address,
        ),
        value,
        78,
    );
    // Use a Release_Store to ensure that the store of the pointer into the
    // table is not reordered after the store of the handle. Otherwise, other
    // threads may access an uninitialized table entry and crash.
    let location = field_address as *mut u32;
    AsAtomic32::Release_Store_u32(location, handle);
    handle
}

#[inline(always)]
pub unsafe fn InitExternalPointerField_80(
    host_address: usize,
    field_address: usize,
    mut isolate: IsolateForSandbox,
    value: usize,
) -> u32 {
    let table: *mut ExternalPointerTable =
        IsolateForSandbox::GetExternalPointerTableFor(&raw mut isolate, ExternalPointerTagRange::new(80));
    let handle = ExternalPointerTable::AllocateAndInitializeEntry(
        table,
        IsolateForSandbox::GetExternalPointerTableSpaceFor(
            &raw mut isolate,
            ExternalPointerTagRange::new(80),
            host_address,
        ),
        value,
        80,
    );
    // Use a Release_Store to ensure that the store of the pointer into the
    // table is not reordered after the store of the handle. Otherwise, other
    // threads may access an uninitialized table entry and crash.
    let location = field_address as *mut u32;
    AsAtomic32::Release_Store_u32(location, handle);
    handle
}

#[inline(always)]
pub unsafe fn InitExternalPointerField_97(
    host_address: usize,
    field_address: usize,
    mut isolate: IsolateForSandbox,
    value: usize,
) -> u32 {
    let table: *mut ExternalPointerTable =
        IsolateForSandbox::GetExternalPointerTableFor(&raw mut isolate, ExternalPointerTagRange::new(97));
    let handle = ExternalPointerTable::AllocateAndInitializeEntry(
        table,
        IsolateForSandbox::GetExternalPointerTableSpaceFor(
            &raw mut isolate,
            ExternalPointerTagRange::new(97),
            host_address,
        ),
        value,
        97,
    );
    // Use a Release_Store to ensure that the store of the pointer into the
    // table is not reordered after the store of the handle. Otherwise, other
    // threads may access an uninitialized table entry and crash.
    let location = field_address as *mut u32;
    AsAtomic32::Release_Store_u32(location, handle);
    handle
}

#[inline(always)]
pub unsafe fn InitExternalPointerField_81(
    host_address: usize,
    field_address: usize,
    mut isolate: IsolateForSandbox,
    value: usize,
) -> u32 {
    let table: *mut ExternalPointerTable =
        IsolateForSandbox::GetExternalPointerTableFor(&raw mut isolate, ExternalPointerTagRange::new(81));
    let handle = ExternalPointerTable::AllocateAndInitializeEntry(
        table,
        IsolateForSandbox::GetExternalPointerTableSpaceFor(
            &raw mut isolate,
            ExternalPointerTagRange::new(81),
            host_address,
        ),
        value,
        81,
    );
    // Use a Release_Store to ensure that the store of the pointer into the
    // table is not reordered after the store of the handle. Otherwise, other
    // threads may access an uninitialized table entry and crash.
    let location = field_address as *mut u32;
    AsAtomic32::Release_Store_u32(location, handle);
    handle
}

#[inline(always)]
pub unsafe fn InitExternalPointerField_58(
    host_address: usize,
    field_address: usize,
    mut isolate: IsolateForSandbox,
    value: usize,
) -> u32 {
    let table: *mut ExternalPointerTable =
        IsolateForSandbox::GetExternalPointerTableFor(&raw mut isolate, ExternalPointerTagRange::new(58));
    let handle = ExternalPointerTable::AllocateAndInitializeEntry(
        table,
        IsolateForSandbox::GetExternalPointerTableSpaceFor(
            &raw mut isolate,
            ExternalPointerTagRange::new(58),
            host_address,
        ),
        value,
        58,
    );
    // Use a Release_Store to ensure that the store of the pointer into the
    // table is not reordered after the store of the handle. Otherwise, other
    // threads may access an uninitialized table entry and crash.
    let location = field_address as *mut u32;
    AsAtomic32::Release_Store_u32(location, handle);
    handle
}

#[inline(always)]
pub unsafe fn InitExternalPointerField_1(
    host_address: usize,
    field_address: usize,
    mut isolate: IsolateForSandbox,
    value: usize,
) -> u32 {
    let table: *mut ExternalPointerTable =
        IsolateForSandbox::GetExternalPointerTableFor(&raw mut isolate, ExternalPointerTagRange::new(1));
    let handle = ExternalPointerTable::AllocateAndInitializeEntry(
        table,
        IsolateForSandbox::GetExternalPointerTableSpaceFor(
            &raw mut isolate,
            ExternalPointerTagRange::new(1),
            host_address,
        ),
        value,
        1,
    );
    // Use a Release_Store to ensure that the store of the pointer into the
    // table is not reordered after the store of the handle. Otherwise, other
    // threads may access an uninitialized table entry and crash.
    let location = field_address as *mut u32;
    AsAtomic32::Release_Store_u32(location, handle);
    handle
}

#[inline(always)]
pub unsafe fn InitExternalPointerField_88(
    host_address: usize,
    field_address: usize,
    mut isolate: IsolateForSandbox,
    value: usize,
) -> u32 {
    let table: *mut ExternalPointerTable =
        IsolateForSandbox::GetExternalPointerTableFor(&raw mut isolate, ExternalPointerTagRange::new(88));
    let handle = ExternalPointerTable::AllocateAndInitializeEntry(
        table,
        IsolateForSandbox::GetExternalPointerTableSpaceFor(
            &raw mut isolate,
            ExternalPointerTagRange::new(88),
            host_address,
        ),
        value,
        88,
    );
    // Use a Release_Store to ensure that the store of the pointer into the
    // table is not reordered after the store of the handle. Otherwise, other
    // threads may access an uninitialized table entry and crash.
    let location = field_address as *mut u32;
    AsAtomic32::Release_Store_u32(location, handle);
    handle
}

#[inline(always)]
pub unsafe fn InitExternalPointerField_95(
    host_address: usize,
    field_address: usize,
    mut isolate: IsolateForSandbox,
    value: usize,
) -> u32 {
    let table: *mut ExternalPointerTable =
        IsolateForSandbox::GetExternalPointerTableFor(&raw mut isolate, ExternalPointerTagRange::new(95));
    let handle = ExternalPointerTable::AllocateAndInitializeEntry(
        table,
        IsolateForSandbox::GetExternalPointerTableSpaceFor(
            &raw mut isolate,
            ExternalPointerTagRange::new(95),
            host_address,
        ),
        value,
        95,
    );
    // Use a Release_Store to ensure that the store of the pointer into the
    // table is not reordered after the store of the handle. Otherwise, other
    // threads may access an uninitialized table entry and crash.
    let location = field_address as *mut u32;
    AsAtomic32::Release_Store_u32(location, handle);
    handle
}

#[inline(always)]
pub unsafe fn InitExternalPointerField_92(
    host_address: usize,
    field_address: usize,
    mut isolate: IsolateForSandbox,
    value: usize,
) -> u32 {
    let table: *mut ExternalPointerTable =
        IsolateForSandbox::GetExternalPointerTableFor(&raw mut isolate, ExternalPointerTagRange::new(92));
    let handle = ExternalPointerTable::AllocateAndInitializeEntry(
        table,
        IsolateForSandbox::GetExternalPointerTableSpaceFor(
            &raw mut isolate,
            ExternalPointerTagRange::new(92),
            host_address,
        ),
        value,
        92,
    );
    // Use a Release_Store to ensure that the store of the pointer into the
    // table is not reordered after the store of the handle. Otherwise, other
    // threads may access an uninitialized table entry and crash.
    let location = field_address as *mut u32;
    AsAtomic32::Release_Store_u32(location, handle);
    handle
}

#[inline(always)]
pub unsafe fn InitExternalPointerField_89(
    host_address: usize,
    field_address: usize,
    mut isolate: IsolateForSandbox,
    value: usize,
) -> u32 {
    let table: *mut ExternalPointerTable =
        IsolateForSandbox::GetExternalPointerTableFor(&raw mut isolate, ExternalPointerTagRange::new(89));
    let handle = ExternalPointerTable::AllocateAndInitializeEntry(
        table,
        IsolateForSandbox::GetExternalPointerTableSpaceFor(
            &raw mut isolate,
            ExternalPointerTagRange::new(89),
            host_address,
        ),
        value,
        89,
    );
    // Use a Release_Store to ensure that the store of the pointer into the
    // table is not reordered after the store of the handle. Otherwise, other
    // threads may access an uninitialized table entry and crash.
    let location = field_address as *mut u32;
    AsAtomic32::Release_Store_u32(location, handle);
    handle
}

#[inline(always)]
pub unsafe fn InitExternalPointerField_90(
    host_address: usize,
    field_address: usize,
    mut isolate: IsolateForSandbox,
    value: usize,
) -> u32 {
    let table: *mut ExternalPointerTable =
        IsolateForSandbox::GetExternalPointerTableFor(&raw mut isolate, ExternalPointerTagRange::new(90));
    let handle = ExternalPointerTable::AllocateAndInitializeEntry(
        table,
        IsolateForSandbox::GetExternalPointerTableSpaceFor(
            &raw mut isolate,
            ExternalPointerTagRange::new(90),
            host_address,
        ),
        value,
        90,
    );
    // Use a Release_Store to ensure that the store of the pointer into the
    // table is not reordered after the store of the handle. Otherwise, other
    // threads may access an uninitialized table entry and crash.
    let location = field_address as *mut u32;
    AsAtomic32::Release_Store_u32(location, handle);
    handle
}

#[inline(always)]
pub unsafe fn InitExternalPointerField_94(
    host_address: usize,
    field_address: usize,
    mut isolate: IsolateForSandbox,
    value: usize,
) -> u32 {
    let table: *mut ExternalPointerTable =
        IsolateForSandbox::GetExternalPointerTableFor(&raw mut isolate, ExternalPointerTagRange::new(94));
    let handle = ExternalPointerTable::AllocateAndInitializeEntry(
        table,
        IsolateForSandbox::GetExternalPointerTableSpaceFor(
            &raw mut isolate,
            ExternalPointerTagRange::new(94),
            host_address,
        ),
        value,
        94,
    );
    // Use a Release_Store to ensure that the store of the pointer into the
    // table is not reordered after the store of the handle. Otherwise, other
    // threads may access an uninitialized table entry and crash.
    let location = field_address as *mut u32;
    AsAtomic32::Release_Store_u32(location, handle);
    handle
}

#[inline(always)]
pub unsafe fn InitExternalPointerField_93(
    host_address: usize,
    field_address: usize,
    mut isolate: IsolateForSandbox,
    value: usize,
) -> u32 {
    let table: *mut ExternalPointerTable =
        IsolateForSandbox::GetExternalPointerTableFor(&raw mut isolate, ExternalPointerTagRange::new(93));
    let handle = ExternalPointerTable::AllocateAndInitializeEntry(
        table,
        IsolateForSandbox::GetExternalPointerTableSpaceFor(
            &raw mut isolate,
            ExternalPointerTagRange::new(93),
            host_address,
        ),
        value,
        93,
    );
    // Use a Release_Store to ensure that the store of the pointer into the
    // table is not reordered after the store of the handle. Otherwise, other
    // threads may access an uninitialized table entry and crash.
    let location = field_address as *mut u32;
    AsAtomic32::Release_Store_u32(location, handle);
    handle
}

#[inline(always)]
pub unsafe fn InitExternalPointerField_91(
    host_address: usize,
    field_address: usize,
    mut isolate: IsolateForSandbox,
    value: usize,
) -> u32 {
    let table: *mut ExternalPointerTable =
        IsolateForSandbox::GetExternalPointerTableFor(&raw mut isolate, ExternalPointerTagRange::new(91));
    let handle = ExternalPointerTable::AllocateAndInitializeEntry(
        table,
        IsolateForSandbox::GetExternalPointerTableSpaceFor(
            &raw mut isolate,
            ExternalPointerTagRange::new(91),
            host_address,
        ),
        value,
        91,
    );
    // Use a Release_Store to ensure that the store of the pointer into the
    // table is not reordered after the store of the handle. Otherwise, other
    // threads may access an uninitialized table entry and crash.
    let location = field_address as *mut u32;
    AsAtomic32::Release_Store_u32(location, handle);
    handle
}

#[inline(always)]
pub unsafe fn InitExternalPointerField_85(
    host_address: usize,
    field_address: usize,
    mut isolate: IsolateForSandbox,
    value: usize,
) -> u32 {
    let table: *mut ExternalPointerTable =
        IsolateForSandbox::GetExternalPointerTableFor(&raw mut isolate, ExternalPointerTagRange::new(85));
    let handle = ExternalPointerTable::AllocateAndInitializeEntry(
        table,
        IsolateForSandbox::GetExternalPointerTableSpaceFor(
            &raw mut isolate,
            ExternalPointerTagRange::new(85),
            host_address,
        ),
        value,
        85,
    );
    // Use a Release_Store to ensure that the store of the pointer into the
    // table is not reordered after the store of the handle. Otherwise, other
    // threads may access an uninitialized table entry and crash.
    let location = field_address as *mut u32;
    AsAtomic32::Release_Store_u32(location, handle);
    handle
}

#[inline(always)]
pub unsafe fn InitExternalPointerField_84(
    host_address: usize,
    field_address: usize,
    mut isolate: IsolateForSandbox,
    value: usize,
) -> u32 {
    let table: *mut ExternalPointerTable =
        IsolateForSandbox::GetExternalPointerTableFor(&raw mut isolate, ExternalPointerTagRange::new(84));
    let handle = ExternalPointerTable::AllocateAndInitializeEntry(
        table,
        IsolateForSandbox::GetExternalPointerTableSpaceFor(
            &raw mut isolate,
            ExternalPointerTagRange::new(84),
            host_address,
        ),
        value,
        84,
    );
    // Use a Release_Store to ensure that the store of the pointer into the
    // table is not reordered after the store of the handle. Otherwise, other
    // threads may access an uninitialized table entry and crash.
    let location = field_address as *mut u32;
    AsAtomic32::Release_Store_u32(location, handle);
    handle
}

#[inline(always)]
pub unsafe fn InitExternalPointerField_83(
    host_address: usize,
    field_address: usize,
    mut isolate: IsolateForSandbox,
    value: usize,
) -> u32 {
    let table: *mut ExternalPointerTable =
        IsolateForSandbox::GetExternalPointerTableFor(&raw mut isolate, ExternalPointerTagRange::new(83));
    let handle = ExternalPointerTable::AllocateAndInitializeEntry(
        table,
        IsolateForSandbox::GetExternalPointerTableSpaceFor(
            &raw mut isolate,
            ExternalPointerTagRange::new(83),
            host_address,
        ),
        value,
        83,
    );
    // Use a Release_Store to ensure that the store of the pointer into the
    // table is not reordered after the store of the handle. Otherwise, other
    // threads may access an uninitialized table entry and crash.
    let location = field_address as *mut u32;
    AsAtomic32::Release_Store_u32(location, handle);
    handle
}

#[inline(always)]
pub unsafe fn InitExternalPointerField_82(
    host_address: usize,
    field_address: usize,
    mut isolate: IsolateForSandbox,
    value: usize,
) -> u32 {
    let table: *mut ExternalPointerTable =
        IsolateForSandbox::GetExternalPointerTableFor(&raw mut isolate, ExternalPointerTagRange::new(82));
    let handle = ExternalPointerTable::AllocateAndInitializeEntry(
        table,
        IsolateForSandbox::GetExternalPointerTableSpaceFor(
            &raw mut isolate,
            ExternalPointerTagRange::new(82),
            host_address,
        ),
        value,
        82,
    );
    // Use a Release_Store to ensure that the store of the pointer into the
    // table is not reordered after the store of the handle. Otherwise, other
    // threads may access an uninitialized table entry and crash.
    let location = field_address as *mut u32;
    AsAtomic32::Release_Store_u32(location, handle);
    handle
}

#[inline(always)]
pub unsafe fn InitExternalPointerField_87(
    host_address: usize,
    field_address: usize,
    mut isolate: IsolateForSandbox,
    value: usize,
) -> u32 {
    let table: *mut ExternalPointerTable =
        IsolateForSandbox::GetExternalPointerTableFor(&raw mut isolate, ExternalPointerTagRange::new(87));
    let handle = ExternalPointerTable::AllocateAndInitializeEntry(
        table,
        IsolateForSandbox::GetExternalPointerTableSpaceFor(
            &raw mut isolate,
            ExternalPointerTagRange::new(87),
            host_address,
        ),
        value,
        87,
    );
    // Use a Release_Store to ensure that the store of the pointer into the
    // table is not reordered after the store of the handle. Otherwise, other
    // threads may access an uninitialized table entry and crash.
    let location = field_address as *mut u32;
    AsAtomic32::Release_Store_u32(location, handle);
    handle
}

#[inline(always)]
pub unsafe fn InitExternalPointerField_96(
    host_address: usize,
    field_address: usize,
    mut isolate: IsolateForSandbox,
    value: usize,
) -> u32 {
    let table: *mut ExternalPointerTable =
        IsolateForSandbox::GetExternalPointerTableFor(&raw mut isolate, ExternalPointerTagRange::new(96));
    let handle = ExternalPointerTable::AllocateAndInitializeEntry(
        table,
        IsolateForSandbox::GetExternalPointerTableSpaceFor(
            &raw mut isolate,
            ExternalPointerTagRange::new(96),
            host_address,
        ),
        value,
        96,
    );
    // Use a Release_Store to ensure that the store of the pointer into the
    // table is not reordered after the store of the handle. Otherwise, other
    // threads may access an uninitialized table entry and crash.
    let location = field_address as *mut u32;
    AsAtomic32::Release_Store_u32(location, handle);
    handle
}

#[inline(always)]
pub unsafe fn InitExternalPointerField(
    host_address: usize,
    field_address: usize,
    mut isolate: IsolateForSandbox,
    tag: ExternalPointerTag,
    value: usize,
) -> u32 {
    let table: *mut ExternalPointerTable =
        IsolateForSandbox::GetExternalPointerTableFor(&raw mut isolate, ExternalPointerTagRange::new(tag));
    let handle = ExternalPointerTable::AllocateAndInitializeEntry(
        table,
        IsolateForSandbox::GetExternalPointerTableSpaceFor(
            &raw mut isolate,
            ExternalPointerTagRange::new(tag),
            host_address,
        ),
        value,
        tag,
    );
    // Use a Release_Store to ensure that the store of the pointer into the
    // table is not reordered after the store of the handle. Otherwise, other
    // threads may access an uninitialized table entry and crash.
    let location = field_address as *mut u32;
    AsAtomic32::Release_Store_u32(location, handle);
    handle
}

#[inline(always)]
pub unsafe fn Relaxed_ReadExternalPointerHandle(field_address: usize) -> u32 {
    // Handles may be written to objects from other threads so the handle needs
    // to be loaded atomically. We assume that the access to the table cannot
    // be reordered before the load of the handle due to the data dependency
    // between the two accesses and therefore use relaxed memory ordering, but
    // technically we should use memory_order_consume here.
    let location = field_address as *mut u32;
    AsAtomic32::Relaxed_Load_u32(location)
}

#[inline(always)]
pub unsafe fn ReadExternalPointerField_58_58(field_address: usize, mut isolate: IsolateForSandbox) -> usize {
    let handle = Relaxed_ReadExternalPointerHandle(field_address);
    ExternalPointerTable::Get(
        IsolateForSandbox::GetExternalPointerTableFor(
            &raw mut isolate,
            ExternalPointerTagRange { first: 58, last: 58 },
        ),
        handle,
        ExternalPointerTagRange { first: 58, last: 58 },
    )
}

#[inline(always)]
pub unsafe fn ReadExternalPointerField_59_59(field_address: usize, mut isolate: IsolateForSandbox) -> usize {
    let handle = Relaxed_ReadExternalPointerHandle(field_address);
    ExternalPointerTable::Get(
        IsolateForSandbox::GetExternalPointerTableFor(
            &raw mut isolate,
            ExternalPointerTagRange { first: kAccessorInfoGetterTag, last: kAccessorInfoGetterTag },
        ),
        handle,
        ExternalPointerTagRange { first: kAccessorInfoGetterTag, last: kAccessorInfoGetterTag },
    )
}

#[inline(always)]
pub unsafe fn ReadExternalPointerField_60_60(field_address: usize, mut isolate: IsolateForSandbox) -> usize {
    let handle = Relaxed_ReadExternalPointerHandle(field_address);
    ExternalPointerTable::Get(
        IsolateForSandbox::GetExternalPointerTableFor(
            &raw mut isolate,
            ExternalPointerTagRange { first: kAccessorInfoSetterTag, last: kAccessorInfoSetterTag },
        ),
        handle,
        ExternalPointerTagRange { first: kAccessorInfoSetterTag, last: kAccessorInfoSetterTag },
    )
}

#[inline(always)]
pub unsafe fn ReadExternalPointerField_61_61(field_address: usize, mut isolate: IsolateForSandbox) -> usize {
    let handle = Relaxed_ReadExternalPointerHandle(field_address);
    ExternalPointerTable::Get(
        IsolateForSandbox::GetExternalPointerTableFor(
            &raw mut isolate,
            ExternalPointerTagRange { first: 61, last: 61 },
        ),
        handle,
        ExternalPointerTagRange { first: 61, last: 61 },
    )
}

#[inline(always)]
pub unsafe fn ReadExternalPointerField_62_62(field_address: usize, mut isolate: IsolateForSandbox) -> usize {
    let handle = Relaxed_ReadExternalPointerHandle(field_address);
    ExternalPointerTable::Get(
        IsolateForSandbox::GetExternalPointerTableFor(
            &raw mut isolate,
            ExternalPointerTagRange {
                first: kApiNamedPropertyGetterCallbackTag,
                last: kApiNamedPropertyGetterCallbackTag,
            },
        ),
        handle,
        ExternalPointerTagRange { first: kApiNamedPropertyGetterCallbackTag, last: kApiNamedPropertyGetterCallbackTag },
    )
}

#[inline(always)]
pub unsafe fn ReadExternalPointerField_63_63(field_address: usize, mut isolate: IsolateForSandbox) -> usize {
    let handle = Relaxed_ReadExternalPointerHandle(field_address);
    ExternalPointerTable::Get(
        IsolateForSandbox::GetExternalPointerTableFor(
            &raw mut isolate,
            ExternalPointerTagRange {
                first: kApiNamedPropertySetterCallbackTag,
                last: kApiNamedPropertySetterCallbackTag,
            },
        ),
        handle,
        ExternalPointerTagRange { first: kApiNamedPropertySetterCallbackTag, last: kApiNamedPropertySetterCallbackTag },
    )
}

#[inline(always)]
pub unsafe fn ReadExternalPointerField_64_64(field_address: usize, mut isolate: IsolateForSandbox) -> usize {
    let handle = Relaxed_ReadExternalPointerHandle(field_address);
    ExternalPointerTable::Get(
        IsolateForSandbox::GetExternalPointerTableFor(
            &raw mut isolate,
            ExternalPointerTagRange {
                first: kApiNamedPropertyDescriptorCallbackTag,
                last: kApiNamedPropertyDescriptorCallbackTag,
            },
        ),
        handle,
        ExternalPointerTagRange {
            first: kApiNamedPropertyDescriptorCallbackTag,
            last: kApiNamedPropertyDescriptorCallbackTag,
        },
    )
}

#[inline(always)]
pub unsafe fn ReadExternalPointerField_65_65(field_address: usize, mut isolate: IsolateForSandbox) -> usize {
    let handle = Relaxed_ReadExternalPointerHandle(field_address);
    ExternalPointerTable::Get(
        IsolateForSandbox::GetExternalPointerTableFor(
            &raw mut isolate,
            ExternalPointerTagRange {
                first: kApiNamedPropertyDefinerCallbackTag,
                last: kApiNamedPropertyDefinerCallbackTag,
            },
        ),
        handle,
        ExternalPointerTagRange {
            first: kApiNamedPropertyDefinerCallbackTag,
            last: kApiNamedPropertyDefinerCallbackTag,
        },
    )
}

#[inline(always)]
pub unsafe fn ReadExternalPointerField_66_66(field_address: usize, mut isolate: IsolateForSandbox) -> usize {
    let handle = Relaxed_ReadExternalPointerHandle(field_address);
    ExternalPointerTable::Get(
        IsolateForSandbox::GetExternalPointerTableFor(
            &raw mut isolate,
            ExternalPointerTagRange {
                first: kApiNamedPropertyDeleterCallbackTag,
                last: kApiNamedPropertyDeleterCallbackTag,
            },
        ),
        handle,
        ExternalPointerTagRange {
            first: kApiNamedPropertyDeleterCallbackTag,
            last: kApiNamedPropertyDeleterCallbackTag,
        },
    )
}

#[inline(always)]
pub unsafe fn ReadExternalPointerField_67_67(field_address: usize, mut isolate: IsolateForSandbox) -> usize {
    let handle = Relaxed_ReadExternalPointerHandle(field_address);
    ExternalPointerTable::Get(
        IsolateForSandbox::GetExternalPointerTableFor(
            &raw mut isolate,
            ExternalPointerTagRange {
                first: kApiNamedPropertyEnumeratorCallbackTag,
                last: kApiNamedPropertyEnumeratorCallbackTag,
            },
        ),
        handle,
        ExternalPointerTagRange {
            first: kApiNamedPropertyEnumeratorCallbackTag,
            last: kApiNamedPropertyEnumeratorCallbackTag,
        },
    )
}

#[inline(always)]
pub unsafe fn ReadExternalPointerField_68_68(field_address: usize, mut isolate: IsolateForSandbox) -> usize {
    let handle = Relaxed_ReadExternalPointerHandle(field_address);
    ExternalPointerTable::Get(
        IsolateForSandbox::GetExternalPointerTableFor(
            &raw mut isolate,
            ExternalPointerTagRange {
                first: kApiIndexedPropertyQueryCallbackTag,
                last: kApiIndexedPropertyQueryCallbackTag,
            },
        ),
        handle,
        ExternalPointerTagRange {
            first: kApiIndexedPropertyQueryCallbackTag,
            last: kApiIndexedPropertyQueryCallbackTag,
        },
    )
}

#[inline(always)]
pub unsafe fn ReadExternalPointerField_69_69(field_address: usize, mut isolate: IsolateForSandbox) -> usize {
    let handle = Relaxed_ReadExternalPointerHandle(field_address);
    ExternalPointerTable::Get(
        IsolateForSandbox::GetExternalPointerTableFor(
            &raw mut isolate,
            ExternalPointerTagRange {
                first: kApiIndexedPropertyGetterCallbackTag,
                last: kApiIndexedPropertyGetterCallbackTag,
            },
        ),
        handle,
        ExternalPointerTagRange {
            first: kApiIndexedPropertyGetterCallbackTag,
            last: kApiIndexedPropertyGetterCallbackTag,
        },
    )
}

#[inline(always)]
pub unsafe fn ReadExternalPointerField_70_70(field_address: usize, mut isolate: IsolateForSandbox) -> usize {
    let handle = Relaxed_ReadExternalPointerHandle(field_address);
    ExternalPointerTable::Get(
        IsolateForSandbox::GetExternalPointerTableFor(
            &raw mut isolate,
            ExternalPointerTagRange {
                first: kApiIndexedPropertySetterCallbackTag,
                last: kApiIndexedPropertySetterCallbackTag,
            },
        ),
        handle,
        ExternalPointerTagRange {
            first: kApiIndexedPropertySetterCallbackTag,
            last: kApiIndexedPropertySetterCallbackTag,
        },
    )
}

#[inline(always)]
pub unsafe fn ReadExternalPointerField_71_71(field_address: usize, mut isolate: IsolateForSandbox) -> usize {
    let handle = Relaxed_ReadExternalPointerHandle(field_address);
    ExternalPointerTable::Get(
        IsolateForSandbox::GetExternalPointerTableFor(
            &raw mut isolate,
            ExternalPointerTagRange {
                first: kApiIndexedPropertyDescriptorCallbackTag,
                last: kApiIndexedPropertyDescriptorCallbackTag,
            },
        ),
        handle,
        ExternalPointerTagRange {
            first: kApiIndexedPropertyDescriptorCallbackTag,
            last: kApiIndexedPropertyDescriptorCallbackTag,
        },
    )
}

#[inline(always)]
pub unsafe fn ReadExternalPointerField_72_72(field_address: usize, mut isolate: IsolateForSandbox) -> usize {
    let handle = Relaxed_ReadExternalPointerHandle(field_address);
    ExternalPointerTable::Get(
        IsolateForSandbox::GetExternalPointerTableFor(
            &raw mut isolate,
            ExternalPointerTagRange {
                first: kApiIndexedPropertyDefinerCallbackTag,
                last: kApiIndexedPropertyDefinerCallbackTag,
            },
        ),
        handle,
        ExternalPointerTagRange {
            first: kApiIndexedPropertyDefinerCallbackTag,
            last: kApiIndexedPropertyDefinerCallbackTag,
        },
    )
}

#[inline(always)]
pub unsafe fn ReadExternalPointerField_73_73(field_address: usize, mut isolate: IsolateForSandbox) -> usize {
    let handle = Relaxed_ReadExternalPointerHandle(field_address);
    ExternalPointerTable::Get(
        IsolateForSandbox::GetExternalPointerTableFor(
            &raw mut isolate,
            ExternalPointerTagRange {
                first: kApiIndexedPropertyDeleterCallbackTag,
                last: kApiIndexedPropertyDeleterCallbackTag,
            },
        ),
        handle,
        ExternalPointerTagRange {
            first: kApiIndexedPropertyDeleterCallbackTag,
            last: kApiIndexedPropertyDeleterCallbackTag,
        },
    )
}

#[inline(always)]
pub unsafe fn ReadExternalPointerField_74_74(field_address: usize, mut isolate: IsolateForSandbox) -> usize {
    let handle = Relaxed_ReadExternalPointerHandle(field_address);
    ExternalPointerTable::Get(
        IsolateForSandbox::GetExternalPointerTableFor(
            &raw mut isolate,
            ExternalPointerTagRange {
                first: kApiIndexedPropertyEnumeratorCallbackTag,
                last: kApiIndexedPropertyEnumeratorCallbackTag,
            },
        ),
        handle,
        ExternalPointerTagRange {
            first: kApiIndexedPropertyEnumeratorCallbackTag,
            last: kApiIndexedPropertyEnumeratorCallbackTag,
        },
    )
}

#[inline(always)]
pub unsafe fn ReadExternalPointerField_75_75(field_address: usize, mut isolate: IsolateForSandbox) -> usize {
    let handle = Relaxed_ReadExternalPointerHandle(field_address);
    ExternalPointerTable::Get(
        IsolateForSandbox::GetExternalPointerTableFor(
            &raw mut isolate,
            ExternalPointerTagRange {
                first: kApiIndexedPropertyIndexOfCallbackTag,
                last: kApiIndexedPropertyIndexOfCallbackTag,
            },
        ),
        handle,
        ExternalPointerTagRange {
            first: kApiIndexedPropertyIndexOfCallbackTag,
            last: kApiIndexedPropertyIndexOfCallbackTag,
        },
    )
}

#[inline(always)]
pub unsafe fn ReadExternalPointerField_76_76(field_address: usize, mut isolate: IsolateForSandbox) -> usize {
    let handle = Relaxed_ReadExternalPointerHandle(field_address);
    ExternalPointerTable::Get(
        IsolateForSandbox::GetExternalPointerTableFor(
            &raw mut isolate,
            ExternalPointerTagRange { first: 76, last: 76 },
        ),
        handle,
        ExternalPointerTagRange { first: 76, last: 76 },
    )
}

#[inline(always)]
pub unsafe fn ReadExternalPointerField_78_78(field_address: usize, mut isolate: IsolateForSandbox) -> usize {
    let handle = Relaxed_ReadExternalPointerHandle(field_address);
    ExternalPointerTable::Get(
        IsolateForSandbox::GetExternalPointerTableFor(
            &raw mut isolate,
            ExternalPointerTagRange { first: kApiAccessCheckCallbackTag, last: kApiAccessCheckCallbackTag },
        ),
        handle,
        ExternalPointerTagRange { first: kApiAccessCheckCallbackTag, last: kApiAccessCheckCallbackTag },
    )
}

#[inline(always)]
pub unsafe fn ReadExternalPointerField_79_79(field_address: usize, mut isolate: IsolateForSandbox) -> usize {
    let handle = Relaxed_ReadExternalPointerHandle(field_address);
    ExternalPointerTable::Get(
        IsolateForSandbox::GetExternalPointerTableFor(
            &raw mut isolate,
            ExternalPointerTagRange {
                first: kApiAbortScriptExecutionCallbackTag,
                last: kApiAbortScriptExecutionCallbackTag,
            },
        ),
        handle,
        ExternalPointerTagRange {
            first: kApiAbortScriptExecutionCallbackTag,
            last: kApiAbortScriptExecutionCallbackTag,
        },
    )
}

#[inline(always)]
pub unsafe fn ReadExternalPointerField_80_80(field_address: usize, mut isolate: IsolateForSandbox) -> usize {
    let handle = Relaxed_ReadExternalPointerHandle(field_address);
    ExternalPointerTable::Get(
        IsolateForSandbox::GetExternalPointerTableFor(
            &raw mut isolate,
            ExternalPointerTagRange {
                first: kApiTemporalHostSystemUTCEpochNanosecondsCallbackTag,
                last: kApiTemporalHostSystemUTCEpochNanosecondsCallbackTag,
            },
        ),
        handle,
        ExternalPointerTagRange {
            first: kApiTemporalHostSystemUTCEpochNanosecondsCallbackTag,
            last: kApiTemporalHostSystemUTCEpochNanosecondsCallbackTag,
        },
    )
}

#[inline(always)]
pub unsafe fn ReadExternalPointerField_81_81(field_address: usize, mut isolate: IsolateForSandbox) -> usize {
    let handle = Relaxed_ReadExternalPointerHandle(field_address);
    ExternalPointerTable::Get(
        IsolateForSandbox::GetExternalPointerTableFor(
            &raw mut isolate,
            ExternalPointerTagRange { first: kCFunctionTag, last: kCFunctionTag },
        ),
        handle,
        ExternalPointerTagRange { first: kCFunctionTag, last: kCFunctionTag },
    )
}

#[inline(always)]
pub unsafe fn ReadExternalPointerField_82_82(field_address: usize, mut isolate: IsolateForSandbox) -> usize {
    let handle = Relaxed_ReadExternalPointerHandle(field_address);
    ExternalPointerTable::Get(
        IsolateForSandbox::GetExternalPointerTableFor(
            &raw mut isolate,
            ExternalPointerTagRange { first: kSyntheticModuleTag, last: kSyntheticModuleTag },
        ),
        handle,
        ExternalPointerTagRange { first: kSyntheticModuleTag, last: kSyntheticModuleTag },
    )
}

#[inline(always)]
pub unsafe fn ReadExternalPointerField_83_83(field_address: usize, mut isolate: IsolateForSandbox) -> usize {
    let handle = Relaxed_ReadExternalPointerHandle(field_address);
    ExternalPointerTable::Get(
        IsolateForSandbox::GetExternalPointerTableFor(
            &raw mut isolate,
            ExternalPointerTagRange { first: kMicrotaskCallbackTag, last: kMicrotaskCallbackTag },
        ),
        handle,
        ExternalPointerTagRange { first: kMicrotaskCallbackTag, last: kMicrotaskCallbackTag },
    )
}

#[inline(always)]
pub unsafe fn ReadExternalPointerField_84_84(field_address: usize, mut isolate: IsolateForSandbox) -> usize {
    let handle = Relaxed_ReadExternalPointerHandle(field_address);
    ExternalPointerTable::Get(
        IsolateForSandbox::GetExternalPointerTableFor(
            &raw mut isolate,
            ExternalPointerTagRange { first: kMicrotaskCallbackDataTag, last: kMicrotaskCallbackDataTag },
        ),
        handle,
        ExternalPointerTagRange { first: kMicrotaskCallbackDataTag, last: kMicrotaskCallbackDataTag },
    )
}

#[inline(always)]
pub unsafe fn ReadExternalPointerField_85_85(field_address: usize, mut isolate: IsolateForSandbox) -> usize {
    let handle = Relaxed_ReadExternalPointerHandle(field_address);
    ExternalPointerTable::Get(
        IsolateForSandbox::GetExternalPointerTableFor(
            &raw mut isolate,
            ExternalPointerTagRange { first: kMessageListenerTag, last: kMessageListenerTag },
        ),
        handle,
        ExternalPointerTagRange { first: kMessageListenerTag, last: kMessageListenerTag },
    )
}

#[inline(always)]
pub unsafe fn ReadExternalPointerField_87_87(field_address: usize, mut isolate: IsolateForSandbox) -> usize {
    let handle = Relaxed_ReadExternalPointerHandle(field_address);
    ExternalPointerTable::Get(
        IsolateForSandbox::GetExternalPointerTableFor(
            &raw mut isolate,
            ExternalPointerTagRange {
                first: kWasmFutexManagedObjectWaitListTag,
                last: kWasmFutexManagedObjectWaitListTag,
            },
        ),
        handle,
        ExternalPointerTagRange { first: kWasmFutexManagedObjectWaitListTag, last: kWasmFutexManagedObjectWaitListTag },
    )
}

#[inline(always)]
pub unsafe fn ReadExternalPointerField_88_88(field_address: usize, mut isolate: IsolateForSandbox) -> usize {
    let handle = Relaxed_ReadExternalPointerHandle(field_address);
    ExternalPointerTable::Get(
        IsolateForSandbox::GetExternalPointerTableFor(
            &raw mut isolate,
            ExternalPointerTagRange { first: kIcuBreakIteratorTag, last: kIcuBreakIteratorTag },
        ),
        handle,
        ExternalPointerTagRange { first: kIcuBreakIteratorTag, last: kIcuBreakIteratorTag },
    )
}

#[inline(always)]
pub unsafe fn ReadExternalPointerField_89_89(field_address: usize, mut isolate: IsolateForSandbox) -> usize {
    let handle = Relaxed_ReadExternalPointerHandle(field_address);
    ExternalPointerTable::Get(
        IsolateForSandbox::GetExternalPointerTableFor(
            &raw mut isolate,
            ExternalPointerTagRange { first: kIcuListFormatterTag, last: kIcuListFormatterTag },
        ),
        handle,
        ExternalPointerTagRange { first: kIcuListFormatterTag, last: kIcuListFormatterTag },
    )
}

#[inline(always)]
pub unsafe fn ReadExternalPointerField_90_90(field_address: usize, mut isolate: IsolateForSandbox) -> usize {
    let handle = Relaxed_ReadExternalPointerHandle(field_address);
    ExternalPointerTable::Get(
        IsolateForSandbox::GetExternalPointerTableFor(
            &raw mut isolate,
            ExternalPointerTagRange { first: kIcuLocaleTag, last: kIcuLocaleTag },
        ),
        handle,
        ExternalPointerTagRange { first: kIcuLocaleTag, last: kIcuLocaleTag },
    )
}

#[inline(always)]
pub unsafe fn ReadExternalPointerField_91_91(field_address: usize, mut isolate: IsolateForSandbox) -> usize {
    let handle = Relaxed_ReadExternalPointerHandle(field_address);
    ExternalPointerTable::Get(
        IsolateForSandbox::GetExternalPointerTableFor(
            &raw mut isolate,
            ExternalPointerTagRange { first: kIcuSimpleDateFormatTag, last: kIcuSimpleDateFormatTag },
        ),
        handle,
        ExternalPointerTagRange { first: kIcuSimpleDateFormatTag, last: kIcuSimpleDateFormatTag },
    )
}

#[inline(always)]
pub unsafe fn ReadExternalPointerField_92_92(field_address: usize, mut isolate: IsolateForSandbox) -> usize {
    let handle = Relaxed_ReadExternalPointerHandle(field_address);
    ExternalPointerTable::Get(
        IsolateForSandbox::GetExternalPointerTableFor(
            &raw mut isolate,
            ExternalPointerTagRange { first: kIcuDateIntervalFormatTag, last: kIcuDateIntervalFormatTag },
        ),
        handle,
        ExternalPointerTagRange { first: kIcuDateIntervalFormatTag, last: kIcuDateIntervalFormatTag },
    )
}

#[inline(always)]
pub unsafe fn ReadExternalPointerField_93_93(field_address: usize, mut isolate: IsolateForSandbox) -> usize {
    let handle = Relaxed_ReadExternalPointerHandle(field_address);
    ExternalPointerTable::Get(
        IsolateForSandbox::GetExternalPointerTableFor(
            &raw mut isolate,
            ExternalPointerTagRange { first: kIcuRelativeDateTimeFormatterTag, last: kIcuRelativeDateTimeFormatterTag },
        ),
        handle,
        ExternalPointerTagRange { first: kIcuRelativeDateTimeFormatterTag, last: kIcuRelativeDateTimeFormatterTag },
    )
}

#[inline(always)]
pub unsafe fn ReadExternalPointerField_94_94(field_address: usize, mut isolate: IsolateForSandbox) -> usize {
    let handle = Relaxed_ReadExternalPointerHandle(field_address);
    ExternalPointerTable::Get(
        IsolateForSandbox::GetExternalPointerTableFor(
            &raw mut isolate,
            ExternalPointerTagRange { first: kIcuLocalizedNumberFormatterTag, last: kIcuLocalizedNumberFormatterTag },
        ),
        handle,
        ExternalPointerTagRange { first: kIcuLocalizedNumberFormatterTag, last: kIcuLocalizedNumberFormatterTag },
    )
}

#[inline(always)]
pub unsafe fn ReadExternalPointerField_95_95(field_address: usize, mut isolate: IsolateForSandbox) -> usize {
    let handle = Relaxed_ReadExternalPointerHandle(field_address);
    ExternalPointerTable::Get(
        IsolateForSandbox::GetExternalPointerTableFor(
            &raw mut isolate,
            ExternalPointerTagRange { first: kIcuCollatorTag, last: kIcuCollatorTag },
        ),
        handle,
        ExternalPointerTagRange { first: kIcuCollatorTag, last: kIcuCollatorTag },
    )
}

#[inline(always)]
pub unsafe fn ReadExternalPointerField_97_97(field_address: usize, mut isolate: IsolateForSandbox) -> usize {
    let handle = Relaxed_ReadExternalPointerHandle(field_address);
    ExternalPointerTable::Get(
        IsolateForSandbox::GetExternalPointerTableFor(
            &raw mut isolate,
            ExternalPointerTagRange { first: 97, last: 97 },
        ),
        handle,
        ExternalPointerTagRange { first: 97, last: 97 },
    )
}

#[inline(always)]
pub unsafe fn ReadExternalPointerField(
    field_address: usize,
    mut isolate: IsolateForSandbox,
    tag_range: ExternalPointerTagRange,
) -> usize {
    let handle = Relaxed_ReadExternalPointerHandle(field_address);
    ExternalPointerTable::Get(
        IsolateForSandbox::GetExternalPointerTableFor(&raw mut isolate, tag_range),
        handle,
        tag_range,
    )
}

#[inline(always)]
pub unsafe fn WriteExternalPointerField_59(field_address: usize, mut isolate: IsolateForSandbox, value: usize) {
    let handle = Relaxed_ReadExternalPointerHandle(field_address);
    ExternalPointerTable::Set(
        IsolateForSandbox::GetExternalPointerTableFor(&raw mut isolate, ExternalPointerTagRange::new(59)),
        handle,
        value,
        59,
    );
}

#[inline(always)]
pub unsafe fn WriteExternalPointerField_60(field_address: usize, mut isolate: IsolateForSandbox, value: usize) {
    let handle = Relaxed_ReadExternalPointerHandle(field_address);
    ExternalPointerTable::Set(
        IsolateForSandbox::GetExternalPointerTableFor(&raw mut isolate, ExternalPointerTagRange::new(60)),
        handle,
        value,
        60,
    );
}

#[inline(always)]
pub unsafe fn WriteExternalPointerField_58(field_address: usize, mut isolate: IsolateForSandbox, value: usize) {
    let handle = Relaxed_ReadExternalPointerHandle(field_address);
    ExternalPointerTable::Set(
        IsolateForSandbox::GetExternalPointerTableFor(&raw mut isolate, ExternalPointerTagRange::new(58)),
        handle,
        value,
        58,
    );
}

#[inline(always)]
pub unsafe fn WriteExternalPointerField_1(field_address: usize, mut isolate: IsolateForSandbox, value: usize) {
    let handle = Relaxed_ReadExternalPointerHandle(field_address);
    ExternalPointerTable::Set(
        IsolateForSandbox::GetExternalPointerTableFor(&raw mut isolate, ExternalPointerTagRange::new(1)),
        handle,
        value,
        1,
    );
}

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct ExternalPointerMember_1_1 {
    pub storage_: [i8; 4],
}

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct ExternalPointerMember_18_57 {
    pub storage_: [i8; 4],
}

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct ExternalPointerMember_60_60 {
    pub storage_: [i8; 4],
}

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct ExternalPointerMember_61_61 {
    pub storage_: [i8; 4],
}

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct ExternalPointerMember_64_64 {
    pub storage_: [i8; 4],
}

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct ExternalPointerMember_65_65 {
    pub storage_: [i8; 4],
}

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct ExternalPointerMember_66_66 {
    pub storage_: [i8; 4],
}

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct ExternalPointerMember_67_67 {
    pub storage_: [i8; 4],
}

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct ExternalPointerMember_75_75 {
    pub storage_: [i8; 4],
}

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct ExternalPointerMember_76_76 {
    pub storage_: [i8; 4],
}

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct ExternalPointerMember_77_95 {
    pub storage_: [i8; 4],
}

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct ExternalPointerMember_96_96 {
    pub storage_: [i8; 4],
}

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct ExternalPointerMember_97_97 {
    pub storage_: [i8; 4],
}

impl ExternalPointerMember_1_1 {
    #[inline]
    pub unsafe fn Init(this: *mut Self, host_address: usize, isolate: IsolateForSandbox, value: usize) {
        Self::Init_1(this, host_address, isolate, value);
    }

    #[inline]
    pub unsafe fn store(this: *mut Self, isolate: IsolateForSandbox, value: usize) {
        Self::store_1(this, isolate, value);
    }

    #[inline]
    pub unsafe fn storage_address(this: *const Self) -> usize { &raw const (*this).storage_ as *const i8 as usize }
}

impl ExternalPointerMember_18_57 {
    #[inline]
    pub unsafe fn storage_address(this: *const Self) -> usize { &raw const (*this).storage_ as *const i8 as usize }
}

impl ExternalPointerMember_77_95 {
    #[inline]
    pub unsafe fn storage_address(this: *const Self) -> usize { &raw const (*this).storage_ as *const i8 as usize }
}

impl ExternalPointerMember_97_97 {
    #[inline]
    pub unsafe fn storage_address(this: *const Self) -> usize { &raw const (*this).storage_ as *const i8 as usize }
}

// Specialization of ExternalPointerMember for tags that need callback
// redirection on the simulator.
//
// Currently only supports a single tag instead of a tag range, since different
// tags need different redirection types.
#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct ExternalPointerMember_58_58 {
    pub storage_: [i8; 4],
}

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct ExternalPointerMember_59_59 {
    pub storage_: [i8; 4],
}

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct ExternalPointerMember_62_62 {
    pub storage_: [i8; 4],
}

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct ExternalPointerMember_63_63 {
    pub storage_: [i8; 4],
}

impl ExternalPointerMember_58_58 {
    pub const kRedirectionType: ExternalReference_Type = ExternalReference::DIRECT_API_CALL;

    #[inline]
    pub unsafe fn storage_address(this: *mut Self) -> usize { &raw mut (*this).storage_ as *mut i8 as usize }
}
