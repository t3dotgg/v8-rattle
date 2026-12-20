// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/api/v8-array-buffer-unittest.cc

use crate::include::v8_array_buffer::{
    ArrayBuffer, ArrayBufferBase, BackingStore, BackingStoreInitializationMode, BackingStoreOnFailureMode,
};
use crate::include::v8_context::Context;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_local_handle::Local;
use crate::include::v8_maybe::Maybe;
use crate::include::v8_object::Object;
use crate::include::v8_primitive::{NewStringType, String, Symbol, undefined};
use crate::include::v8_value::Value;
use crate::lib::algorithm::fill;
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::{
    UniquePtrArrayBufferTestBackingStoreByteSpanTest, UniquePtrArrayBufferTestTransferWithDetachKeyTest,
    UniquePtrArrayBufferTestTryAllocateAndPartiallyCommitMemoryNullIsolateTest, allocator, default_delete, make_unique,
    unique_ptr,
};
use crate::lib::string::string;
use crate::src::base::logging::check;
use crate::src::base::strong_alias::{HasGuardRegions, SharedFlag};
use crate::src::execution::isolate::Isolate;
use crate::src::objects::backing_store;
use crate::src::objects::backing_store::WasmMemoryFlag;
use crate::src::utils::allocation::allocate_page_size;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_context;
use crate::test_::unittests::test_utils::{TestWithContext, TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferTestTransferWithDetachKeyTest {
    pub base: TestWithContext,
}

impl ArrayBufferTestTransferWithDetachKeyTest {
    pub unsafe fn test_body(this: *mut Self) {
        let ab = ArrayBuffer::make_usize(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            1,
            BackingStoreInitializationMode::ZeroInitialized,
        );
        let key = Local::<Value>::from_local_symbol(Symbol::make(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            Local::<String>::new(),
        ));
        ArrayBuffer::set_detach_key(Local::<ArrayBuffer>::arrow(&raw const ab), key);
        let global =
            Context::global(Local::<Context>::arrow(&TestWithContext::context(this as *const TestWithContext)));
        let property_name = String::new_from_utf8_literal_with_type::<8, 8>(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            rt::literal(b"test_ab\0"),
            NewStringType::Normal,
        );
        Maybe::<bool>::to_checked(&Object::set(
            Local::<Object>::arrow(&raw const global),
            TestWithContext::context(this as *const TestWithContext),
            Local::<Value>::from_local(property_name),
            Local::<Value>::from_local_array_buffer(ab),
        ));
        {
            rt::object!(try_catch = TryCatch::construct(TestWithIsolate::isolate(this as *const TestWithIsolate)));
            check!(
                TestWithIsolate::try_run_js(this as *mut TestWithIsolate, c"globalThis.test_ab.transfer()".as_ptr())
                    .is_empty(),
                c"TryRunJS(\"globalThis.test_ab.transfer()\").IsEmpty()"
            );
        }
        // Didnot transfer.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"ab->ByteLength()".as_ptr(),
                c"1u".as_ptr(),
                &ArrayBufferBase::byte_length(Local::<ArrayBuffer>::arrow(&raw const ab) as *const ArrayBufferBase),
                &1,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/v8-array-buffer-unittest.cc".as_ptr(),
                        38,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        ArrayBuffer::set_detach_key(
            Local::<ArrayBuffer>::arrow(&raw const ab),
            Local::<Value>::from_local_primitive(undefined(TestWithIsolate::isolate(this as *const TestWithIsolate))),
        );
        TestWithIsolate::run_js(this as *mut TestWithIsolate, c"globalThis.test_ab.transfer()".as_ptr());
        // Transferred.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"ab->ByteLength()".as_ptr(),
                c"0u".as_ptr(),
                &ArrayBufferBase::byte_length(Local::<ArrayBuffer>::arrow(&raw const ab) as *const ArrayBufferBase),
                &0,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/v8-array-buffer-unittest.cc".as_ptr(),
                        44,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ArrayBufferTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"TransferWithDetachKey".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/api/v8-array-buffer-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 23)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/api/v8-array-buffer-unittest.cc".as_ptr(), 23), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/api/v8-array-buffer-unittest.cc".as_ptr(), 23), UniquePtrArrayBufferTestTransferWithDetachKeyTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ArrayBufferTestTransferWithDetachKeyTest>, UniquePtrArrayBufferTestTransferWithDetachKeyTest>(TestFactoryImpl::<ArrayBufferTestTransferWithDetachKeyTest>::new_array_buffer_test_transfer_with_detach_key_test())).0) as *mut TestFactoryBase)
    };
}

impl ArrayBufferTestTransferWithDetachKeyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(ARRAY_BUFFER_TEST_TRANSFER_WITH_DETACH_KEY_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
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
    type_info: std::ptr::null(),
    slots: ArrayBufferTestTransferWithDetachKeyTestVtable {
        destroy: ArrayBufferTestTransferWithDetachKeyTest::destroy,
        delete: |p0| unsafe {
            ArrayBufferTestTransferWithDetachKeyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ArrayBufferTestTransferWithDetachKeyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferTestBackingStoreByteSpanTest {
    pub base: TestWithContext,
}

impl ArrayBufferTestBackingStoreByteSpanTest {
    pub unsafe fn test_body(this: *mut Self) {
        let byte_length: usize = 8;
        rt::scoped!(unique_ptr<BackingStore, default_delete<BackingStore>>, backing_store = ArrayBuffer::new_backing_store(TestWithIsolate::isolate(this as *const TestWithIsolate), byte_length, BackingStoreInitializationMode::ZeroInitialized, BackingStoreOnFailureMode::OutOfMemory));
        let span = BackingStore::byte_span(backing_store.arrow());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut u8, *mut u8>(
                &raw mut gtest_ar,
                c"span.data()".as_ptr(),
                c"static_cast<uint8_t*>(backing_store->Data())".as_ptr(),
                &span.data(),
                &(BackingStore::data(backing_store.arrow()) as *mut u8),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/v8-array-buffer-unittest.cc".as_ptr(),
                        55,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"span.size()".as_ptr(),
                c"backing_store->ByteLength()".as_ptr(),
                &span.size(),
                &BackingStore::byte_length(backing_store.arrow()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/v8-array-buffer-unittest.cc".as_ptr(),
                        56,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        fill::<__wrap_iter<*mut u8>, u8>(span.begin(), span.end(), &0xAB);
        let data = BackingStore::data(backing_store.arrow()) as *const u8;
        for i in 0..byte_length {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<u8, u8>(
                    &raw mut gtest_ar,
                    c"uint8_t{0xAB}".as_ptr(),
                    c"data[i]".as_ptr(),
                    &0xAB,
                    data.add(i),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/api/v8-array-buffer-unittest.cc".as_ptr(),
                            62,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }
}

pub static ARRAY_BUFFER_TEST_BACKING_STORE_BYTE_SPAN_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_array_buffer_test_backing_store_byte_span_test_test_info() {
    *ARRAY_BUFFER_TEST_BACKING_STORE_BYTE_SPAN_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ArrayBufferTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"BackingStoreByteSpan".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/api/v8-array-buffer-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 47)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/api/v8-array-buffer-unittest.cc".as_ptr(), 47), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/api/v8-array-buffer-unittest.cc".as_ptr(), 47), UniquePtrArrayBufferTestBackingStoreByteSpanTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ArrayBufferTestBackingStoreByteSpanTest>, UniquePtrArrayBufferTestBackingStoreByteSpanTest>(TestFactoryImpl::<ArrayBufferTestBackingStoreByteSpanTest>::new_array_buffer_test_backing_store_byte_span_test())).0) as *mut TestFactoryBase)
    };
}

impl ArrayBufferTestBackingStoreByteSpanTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(ARRAY_BUFFER_TEST_BACKING_STORE_BYTE_SPAN_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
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
    type_info: std::ptr::null(),
    slots: ArrayBufferTestBackingStoreByteSpanTestVtable {
        destroy: ArrayBufferTestBackingStoreByteSpanTest::destroy,
        delete: |p0| unsafe {
            ArrayBufferTestBackingStoreByteSpanTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ArrayBufferTestBackingStoreByteSpanTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferTestTryAllocateAndPartiallyCommitMemoryNullIsolateTest {
    pub base: TestWithContext,
}

impl ArrayBufferTestTryAllocateAndPartiallyCommitMemoryNullIsolateTest {
    pub unsafe fn test_body(this: *mut Self) {
        let page_size = allocate_page_size();
        let max_pages: usize = rt::div(usize::MAX, page_size);
        let max_byte_length = max_pages.wrapping_mul(page_size);
        rt::scoped!(unique_ptr<backing_store::BackingStore, default_delete<backing_store::BackingStore>>, backing_store = backing_store::BackingStore::try_allocate_and_partially_commit_memory(std::ptr::null_mut::<Isolate>(), 0, max_byte_length, page_size, 0, max_pages, WasmMemoryFlag::NotWasm, SharedFlag::new(false), HasGuardRegions::new(false)));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<
                unique_ptr<backing_store::BackingStore, default_delete<backing_store::BackingStore>>,
                *mut rt::c_void,
            >(
                &raw mut gtest_ar,
                c"backing_store".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const backing_store,
                &std::ptr::null_mut::<rt::c_void>(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/v8-array-buffer-unittest.cc".as_ptr(),
                        74,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static ARRAY_BUFFER_TEST_TRY_ALLOCATE_AND_PARTIALLY_COMMIT_MEMORY_NULL_ISOLATE_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_array_buffer_test_try_allocate_and_partially_commit_memory_null_isolate_test_test_info() {
    *ARRAY_BUFFER_TEST_TRY_ALLOCATE_AND_PARTIALLY_COMMIT_MEMORY_NULL_ISOLATE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ArrayBufferTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"TryAllocateAndPartiallyCommitMemoryNullIsolate".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/api/v8-array-buffer-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 66)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/api/v8-array-buffer-unittest.cc".as_ptr(), 66), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/api/v8-array-buffer-unittest.cc".as_ptr(), 66), UniquePtrArrayBufferTestTryAllocateAndPartiallyCommitMemoryNullIsolateTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ArrayBufferTestTryAllocateAndPartiallyCommitMemoryNullIsolateTest>, UniquePtrArrayBufferTestTryAllocateAndPartiallyCommitMemoryNullIsolateTest>(TestFactoryImpl::<ArrayBufferTestTryAllocateAndPartiallyCommitMemoryNullIsolateTest>::new_array_buffer_test_try_allocate_and_partially_commit_memory_null_isolate_test())).0) as *mut TestFactoryBase)
    };
}

impl ArrayBufferTestTryAllocateAndPartiallyCommitMemoryNullIsolateTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            rt::table!(ARRAY_BUFFER_TEST_TRY_ALLOCATE_AND_PARTIALLY_COMMIT_MEMORY_NULL_ISOLATE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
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
    type_info: std::ptr::null(),
    slots: ArrayBufferTestTryAllocateAndPartiallyCommitMemoryNullIsolateTestVtable {
        destroy: ArrayBufferTestTryAllocateAndPartiallyCommitMemoryNullIsolateTest::destroy,
        delete: |p0| unsafe {
            ArrayBufferTestTryAllocateAndPartiallyCommitMemoryNullIsolateTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ArrayBufferTestTryAllocateAndPartiallyCommitMemoryNullIsolateTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
