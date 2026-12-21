// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/api/v8-array-buffer-unittest.cc

use std::ptr;
use crate::include::v8_array_buffer::{
    ArrayBuffer, BackingStore, BackingStoreInitializationMode, BackingStoreOnFailureMode,
};
use crate::include::v8_exception::TryCatch;
use crate::include::v8_local_handle::Local;
use crate::include::v8_primitive::{NewStringType, String, Symbol, undefined};
use crate::include::v8_value::Value;
use crate::lib::algorithm::fill;
use crate::lib::memory::{
    UniquePtrArrayBufferTestBackingStoreByteSpanTest, UniquePtrArrayBufferTestTransferWithDetachKeyTest,
    UniquePtrArrayBufferTestTryAllocateAndPartiallyCommitMemoryNullIsolateTest, allocator, default_delete, make_unique,
    unique_ptr,
};
use crate::lib::string::string;
use crate::src::base::logging::check;
use crate::src::base::strong_alias::{HasGuardRegions, SharedFlag};
use crate::src::objects::backing_store;
use crate::src::objects::backing_store::WasmMemoryFlag;
use crate::src::utils::allocation::allocate_page_size;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_context;
use crate::test_::unittests::test_utils::{TestWithContext, TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferTestTransferWithDetachKeyTest {
    pub base: TestWithContext,
}

rt::derives!(ArrayBufferTestTransferWithDetachKeyTest, base: TestWithContext);

impl ArrayBufferTestTransferWithDetachKeyTest {
    pub unsafe fn test_body(&self) {
        let ab =
            ArrayBuffer::make_usize(TestWithIsolate::isolate(self), 1, BackingStoreInitializationMode::ZeroInitialized);
        let key = Local::<Value>::from_local_symbol(Symbol::make(TestWithIsolate::isolate(self), Local::new()));
        ab.set_detach_key(key);
        let global = self.context().global();
        let property_name = String::new_from_utf8_literal_with_type::<8, 8>(
            TestWithIsolate::isolate(self),
            Ptr::new(rt::literal(b"test_ab\0")),
            NewStringType::Normal,
        );
        global.set(self.context(), Local::from_local(property_name), Local::from_local_array_buffer(ab)).to_checked();
        {
            rt::object!(try_catch = TryCatch::construct(TestWithIsolate::isolate(self)));
            check!(
                TestWithIsolate::try_run_js(self, c"globalThis.test_ab.transfer()".p()).is_empty(),
                c"TryRunJS(\"globalThis.test_ab.transfer()\").IsEmpty()"
            );
        }
        // Didnot transfer.
        expect_eq!(
            Ptr::to(&mut ab.byte_length()),
            Ptr::to(&mut 1),
            usize,
            u32,
            c"ab->ByteLength()",
            c"1u",
            c"../../test/unittests/api/v8-array-buffer-unittest.cc",
            38
        );
        ab.set_detach_key(Local::from_local_primitive(undefined(TestWithIsolate::isolate(self))));
        TestWithIsolate::run_js(self, c"globalThis.test_ab.transfer()".p());
        // Transferred.
        expect_eq_2!(
            Ptr::to(&mut ab.byte_length()),
            Ptr::to(&mut 0),
            usize,
            u32,
            c"ab->ByteLength()",
            c"0u",
            c"../../test/unittests/api/v8-array-buffer-unittest.cc",
            44
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ArrayBufferTest".p(), rt::zeroed!(allocator<i8>))).0), c"TransferWithDetachKey".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/v8-array-buffer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 23)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/api/v8-array-buffer-unittest.cc".p(), 23), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/api/v8-array-buffer-unittest.cc".p(), 23), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrArrayBufferTestTransferWithDetachKeyTest>(TestFactoryImpl::<ArrayBufferTestTransferWithDetachKeyTest>::new_array_buffer_test_transfer_with_detach_key_test())).0).release().cast())
    };
}

impl ArrayBufferTestTransferWithDetachKeyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ARRAY_BUFFER_TEST_TRANSFER_WITH_DETACH_KEY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferTestTransferWithDetachKeyTestVtable {
    pub destroy: unsafe fn(*mut ArrayBufferTestTransferWithDetachKeyTest),
    pub delete: unsafe fn(*mut ArrayBufferTestTransferWithDetachKeyTest),
    pub set_up: unsafe fn(*mut ArrayBufferTestTransferWithDetachKeyTest),
    pub tear_down: unsafe fn(*mut ArrayBufferTestTransferWithDetachKeyTest),
    pub test_body: unsafe fn(*mut ArrayBufferTestTransferWithDetachKeyTest),
    pub setup: unsafe fn(*mut ArrayBufferTestTransferWithDetachKeyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ARRAY_BUFFER_TEST_TRANSFER_WITH_DETACH_KEY_TEST_VTABLE: rt::Const<(
    rt::VTable<ArrayBufferTestTransferWithDetachKeyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ArrayBufferTestTransferWithDetachKeyTestVtable {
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
pub struct ArrayBufferTestBackingStoreByteSpanTest {
    pub base: TestWithContext,
}

rt::derives!(ArrayBufferTestBackingStoreByteSpanTest, base: TestWithContext);

impl ArrayBufferTestBackingStoreByteSpanTest {
    pub unsafe fn test_body(&self) {
        let byte_length: usize = 8;
        rt::scoped!(unique_ptr<BackingStore, default_delete<BackingStore>>, backing_store = ArrayBuffer::new_backing_store(TestWithIsolate::isolate(self), byte_length, BackingStoreInitializationMode::ZeroInitialized, BackingStoreOnFailureMode::OutOfMemory));
        let span = backing_store.byte_span();
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_u8_ptr_u8(c"span.data()".p(), c"static_cast<uint8_t*>(backing_store->Data())".p(), Ptr::to(&mut span.data()), Ptr::to(&mut backing_store.data().cast())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/v8-array-buffer-unittest.cc".p(),
                        55,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            Ptr::to(&mut span.size()),
            Ptr::to(&mut backing_store.byte_length()),
            usize,
            usize,
            c"span.size()",
            c"backing_store->ByteLength()",
            c"../../test/unittests/api/v8-array-buffer-unittest.cc",
            56
        );
        fill::<_, u8, _>(span.begin(), span.end(), Ptr::to(&mut 0xAB));
        let data = backing_store.data().cast::<u8>();
        for i in 0..byte_length {
            expect_eq_2!(
                Ptr::to(&mut 0xAB),
                data.add(i),
                u8,
                u8,
                c"uint8_t{0xAB}",
                c"data[i]",
                c"../../test/unittests/api/v8-array-buffer-unittest.cc",
                62
            );
        }
    }
}

pub static ARRAY_BUFFER_TEST_BACKING_STORE_BYTE_SPAN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_array_buffer_test_backing_store_byte_span_test_test_info() {
    *ARRAY_BUFFER_TEST_BACKING_STORE_BYTE_SPAN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ArrayBufferTest".p(), rt::zeroed!(allocator<i8>))).0), c"BackingStoreByteSpan".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/v8-array-buffer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 47)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/api/v8-array-buffer-unittest.cc".p(), 47), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/api/v8-array-buffer-unittest.cc".p(), 47), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrArrayBufferTestBackingStoreByteSpanTest>(TestFactoryImpl::<ArrayBufferTestBackingStoreByteSpanTest>::new_array_buffer_test_backing_store_byte_span_test())).0).release().cast())
    };
}

impl ArrayBufferTestBackingStoreByteSpanTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ARRAY_BUFFER_TEST_BACKING_STORE_BYTE_SPAN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferTestBackingStoreByteSpanTestVtable {
    pub destroy: unsafe fn(*mut ArrayBufferTestBackingStoreByteSpanTest),
    pub delete: unsafe fn(*mut ArrayBufferTestBackingStoreByteSpanTest),
    pub set_up: unsafe fn(*mut ArrayBufferTestBackingStoreByteSpanTest),
    pub tear_down: unsafe fn(*mut ArrayBufferTestBackingStoreByteSpanTest),
    pub test_body: unsafe fn(*mut ArrayBufferTestBackingStoreByteSpanTest),
    pub setup: unsafe fn(*mut ArrayBufferTestBackingStoreByteSpanTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ARRAY_BUFFER_TEST_BACKING_STORE_BYTE_SPAN_TEST_VTABLE: rt::Const<(
    rt::VTable<ArrayBufferTestBackingStoreByteSpanTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ArrayBufferTestBackingStoreByteSpanTestVtable {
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
pub struct ArrayBufferTestTryAllocateAndPartiallyCommitMemoryNullIsolateTest {
    pub base: TestWithContext,
}

rt::derives!(ArrayBufferTestTryAllocateAndPartiallyCommitMemoryNullIsolateTest, base: TestWithContext);

impl ArrayBufferTestTryAllocateAndPartiallyCommitMemoryNullIsolateTest {
    pub unsafe fn test_body(&self) {
        let page_size = allocate_page_size();
        let max_pages: usize = rt::div(usize::MAX, page_size);
        let max_byte_length = max_pages.wrapping_mul(page_size);
        rt::scoped!(unique_ptr<backing_store::BackingStore, default_delete<backing_store::BackingStore>>, backing_store = backing_store::BackingStore::try_allocate_and_partially_commit_memory(Ptr::null(), 0, max_byte_length, page_size, 0, max_pages, WasmMemoryFlag::NotWasm, SharedFlag::new(false), HasGuardRegions::new(false)));
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<unique_ptr<backing_store::BackingStore, default_delete<backing_store::BackingStore>>, Ptr<rt::c_void>, ()>(c"backing_store".p(), c"nullptr".p(), backing_store.p(), Ptr::to(&mut Ptr::null())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/api/v8-array-buffer-unittest.cc".p(),
                    74,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static ARRAY_BUFFER_TEST_TRY_ALLOCATE_AND_PARTIALLY_COMMIT_MEMORY_NULL_ISOLATE_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_array_buffer_test_try_allocate_and_partially_commit_memory_null_isolate_test_test_info() {
    *ARRAY_BUFFER_TEST_TRY_ALLOCATE_AND_PARTIALLY_COMMIT_MEMORY_NULL_ISOLATE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ArrayBufferTest".p(), rt::zeroed!(allocator<i8>))).0), c"TryAllocateAndPartiallyCommitMemoryNullIsolate".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/v8-array-buffer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 66)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/api/v8-array-buffer-unittest.cc".p(), 66), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/api/v8-array-buffer-unittest.cc".p(), 66), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrArrayBufferTestTryAllocateAndPartiallyCommitMemoryNullIsolateTest>(TestFactoryImpl::<ArrayBufferTestTryAllocateAndPartiallyCommitMemoryNullIsolateTest>::new_array_buffer_test_try_allocate_and_partially_commit_memory_null_isolate_test())).0).release().cast())
    };
}

impl ArrayBufferTestTryAllocateAndPartiallyCommitMemoryNullIsolateTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ARRAY_BUFFER_TEST_TRY_ALLOCATE_AND_PARTIALLY_COMMIT_MEMORY_NULL_ISOLATE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferTestTryAllocateAndPartiallyCommitMemoryNullIsolateTestVtable {
    pub destroy: unsafe fn(*mut ArrayBufferTestTryAllocateAndPartiallyCommitMemoryNullIsolateTest),
    pub delete: unsafe fn(*mut ArrayBufferTestTryAllocateAndPartiallyCommitMemoryNullIsolateTest),
    pub set_up: unsafe fn(*mut ArrayBufferTestTryAllocateAndPartiallyCommitMemoryNullIsolateTest),
    pub tear_down: unsafe fn(*mut ArrayBufferTestTryAllocateAndPartiallyCommitMemoryNullIsolateTest),
    pub test_body: unsafe fn(*mut ArrayBufferTestTryAllocateAndPartiallyCommitMemoryNullIsolateTest),
    pub setup: unsafe fn(
        *mut ArrayBufferTestTryAllocateAndPartiallyCommitMemoryNullIsolateTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ARRAY_BUFFER_TEST_TRY_ALLOCATE_AND_PARTIALLY_COMMIT_MEMORY_NULL_ISOLATE_TEST_VTABLE: rt::Const<(
    rt::VTable<ArrayBufferTestTryAllocateAndPartiallyCommitMemoryNullIsolateTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ArrayBufferTestTryAllocateAndPartiallyCommitMemoryNullIsolateTestVtable {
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
