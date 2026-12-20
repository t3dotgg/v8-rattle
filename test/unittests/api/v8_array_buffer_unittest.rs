// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/api/v8-array-buffer-unittest.cc

use crate::include::v8_array_buffer::{
    ArrayBuffer, ArrayBufferBase, BackingStore, backing_store_initialization_mode, backing_store_on_failure_mode,
};
use crate::include::v8_context::Context;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_local_handle::{Local_ArrayBuffer, Local_Context, Local_Object, Local_String_, Local_Value};
use crate::include::v8_maybe::Maybe_bool;
use crate::include::v8_object::Object;
use crate::include::v8_primitive::{String_, Symbol, Undefined, new_string_type};
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::string;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::strong_alias::{HasGuardRegions, SharedFlag};
use crate::src::execution::isolate::Isolate;
use crate::src::objects::backing_store::wasm_memory_flag;
use crate::src::utils::allocation::AllocatePageSize;
use crate::test_::unittests::copies::lib::__algorithm::fill::fill___wrap_iter_u8_ptr_u8;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    make_unique_c2ee, make_unique_d3be, make_unique_f509, unique_ptr_06cd, unique_ptr_178b, unique_ptr_1c99,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_TestWithContext, SuiteApiResolver_TestWithContext,
};
use crate::test_::unittests::test_utils::{TestWithContext, v8_TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferTest_TransferWithDetachKey_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferTest_TransferWithDetachKey_Test_vtable {
    pub destroy: unsafe fn(*mut ArrayBufferTest_TransferWithDetachKey_Test),
    pub delete: unsafe fn(*mut ArrayBufferTest_TransferWithDetachKey_Test),
    pub SetUp: unsafe fn(*mut ArrayBufferTest_TransferWithDetachKey_Test),
    pub TearDown: unsafe fn(*mut ArrayBufferTest_TransferWithDetachKey_Test),
    pub TestBody: unsafe fn(*mut ArrayBufferTest_TransferWithDetachKey_Test),
    pub Setup: unsafe fn(*mut ArrayBufferTest_TransferWithDetachKey_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ArrayBufferTest_TransferWithDetachKey_Test_VTABLE: rt::Const<(
    rt::VTable<ArrayBufferTest_TransferWithDetachKey_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ArrayBufferTest_TransferWithDetachKey_Test_vtable {
        destroy: ArrayBufferTest_TransferWithDetachKey_Test::dtor,
        delete: |p0| unsafe {
            ArrayBufferTest_TransferWithDetachKey_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ArrayBufferTest_TransferWithDetachKey_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ArrayBufferTest_TransferWithDetachKey_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const ArrayBufferTest_TransferWithDetachKey_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let ab = ArrayBuffer::New_usize(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            1,
            backing_store_initialization_mode::kZeroInitialized,
        );
        let key = Local_Value::new_Symbol(Symbol::New(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            Local_String_::new(),
        ));
        ArrayBuffer::SetDetachKey(Local_ArrayBuffer::op_arrow(&raw const ab), key);
        let global =
            Context::Global(Local_Context::op_arrow(&TestWithContext::context(this as *const TestWithContext)));
        let property_name = String_::NewFromUtf8Literal_8(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            c"test_ab".as_ptr() as *const [i8; 8],
            new_string_type::kNormal,
        );
        Maybe_bool::ToChecked(&Object::Set_Local_Context_Local_Value_Local_Value(
            Local_Object::op_arrow(&raw const global),
            TestWithContext::context(this as *const TestWithContext),
            Local_Value::new_String_(property_name),
            Local_Value::new_ArrayBuffer(ab),
        ));
        {
            let mut try_catch = rt::room!(TryCatch);
            TryCatch::ctor(&raw mut try_catch, v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate));
            let _try_catch = rt::guard(&raw mut try_catch);
            rt::check!(
                v8_TestWithIsolate::TryRunJS(
                    this as *mut v8_TestWithIsolate,
                    c"globalThis.test_ab.transfer()".as_ptr()
                )
                .IsEmpty(),
                V8_Fatal,
                c"TryRunJS(\"globalThis.test_ab.transfer()\").IsEmpty()"
            );
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"ab->ByteLength()".as_ptr(),
                c"1u".as_ptr(),
                &ArrayBufferBase::ByteLength(Local_ArrayBuffer::op_arrow(&raw const ab) as *const ArrayBufferBase),
                &1,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-array-buffer-unittest.cc".as_ptr(),
                        38,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        ArrayBuffer::SetDetachKey(
            Local_ArrayBuffer::op_arrow(&raw const ab),
            Local_Value::new_Primitive(Undefined(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate))),
        );
        v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, c"globalThis.test_ab.transfer()".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"ab->ByteLength()".as_ptr(),
                c"0u".as_ptr(),
                &ArrayBufferBase::ByteLength(Local_ArrayBuffer::op_arrow(&raw const ab) as *const ArrayBufferBase),
                &0,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-array-buffer-unittest.cc".as_ptr(),
                        44,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static ArrayBufferTest_TransferWithDetachKey_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ArrayBufferTest_TransferWithDetachKey_Test_test_info_() {
    *ArrayBufferTest_TransferWithDetachKey_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_06cd);
        string::ctor_0(t_1.p(), c"ArrayBufferTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TransferWithDetachKey".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/api/v8-array-buffer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    23,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/api/v8-array-buffer-unittest.cc".as_ptr(),
                23,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/api/v8-array-buffer-unittest.cc".as_ptr(),
                23,
            ),
            unique_ptr_06cd::release({
                *t_4.p() = make_unique_f509();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ArrayBufferTest_TransferWithDetachKey_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferTest_BackingStoreByteSpan_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferTest_BackingStoreByteSpan_Test_vtable {
    pub destroy: unsafe fn(*mut ArrayBufferTest_BackingStoreByteSpan_Test),
    pub delete: unsafe fn(*mut ArrayBufferTest_BackingStoreByteSpan_Test),
    pub SetUp: unsafe fn(*mut ArrayBufferTest_BackingStoreByteSpan_Test),
    pub TearDown: unsafe fn(*mut ArrayBufferTest_BackingStoreByteSpan_Test),
    pub TestBody: unsafe fn(*mut ArrayBufferTest_BackingStoreByteSpan_Test),
    pub Setup: unsafe fn(*mut ArrayBufferTest_BackingStoreByteSpan_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ArrayBufferTest_BackingStoreByteSpan_Test_VTABLE: rt::Const<(
    rt::VTable<ArrayBufferTest_BackingStoreByteSpan_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ArrayBufferTest_BackingStoreByteSpan_Test_vtable {
        destroy: ArrayBufferTest_BackingStoreByteSpan_Test::dtor,
        delete: |p0| unsafe {
            ArrayBufferTest_BackingStoreByteSpan_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ArrayBufferTest_BackingStoreByteSpan_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ArrayBufferTest_BackingStoreByteSpan_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const ArrayBufferTest_BackingStoreByteSpan_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kByteLength: usize = 8;
        let mut backing_store = ArrayBuffer::NewBackingStore_Isolate_ptr(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            kByteLength,
            backing_store_initialization_mode::kZeroInitialized,
            backing_store_on_failure_mode::kOutOfMemory,
        );
        let _backing_store = rt::guard(&raw mut backing_store);
        let span = BackingStore::ByteSpan(backing_store.op_arrow());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_ptr_u8_ptr(
                &raw mut gtest_ar,
                c"span.data()".as_ptr(),
                c"static_cast<uint8_t*>(backing_store->Data())".as_ptr(),
                &span.data(),
                &(BackingStore::Data(backing_store.op_arrow()) as *mut u8),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-array-buffer-unittest.cc".as_ptr(),
                        55,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"span.size()".as_ptr(),
                c"backing_store->ByteLength()".as_ptr(),
                &span.size(),
                &BackingStore::ByteLength(backing_store.op_arrow()),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-array-buffer-unittest.cc".as_ptr(),
                        56,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        fill___wrap_iter_u8_ptr_u8(span.begin(), span.end(), &0xAB);
        let data = BackingStore::Data(backing_store.op_arrow()) as *const u8;
        for i in 0..kByteLength {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_u8_u8(
                    &raw mut gtest_ar,
                    c"uint8_t{0xAB}".as_ptr(),
                    c"data[i]".as_ptr(),
                    &0xAB,
                    data.add(i),
                );
                let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_7, Message);
                        rt::temp!(t_9, AssertHelper);
                        Message::ctor(t_7.p());
                        let a_8 = t_7.live() as *const Message;
                        AssertHelper::ctor(
                            t_9.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/api/v8-array-buffer-unittest.cc".as_ptr(),
                            62,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_9.live(), a_8);
                    }
                }
            }
        }
    }
}

pub static ArrayBufferTest_BackingStoreByteSpan_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ArrayBufferTest_BackingStoreByteSpan_Test_test_info_() {
    *ArrayBufferTest_BackingStoreByteSpan_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1c99);
        string::ctor_0(t_1.p(), c"ArrayBufferTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BackingStoreByteSpan".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/api/v8-array-buffer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    47,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/api/v8-array-buffer-unittest.cc".as_ptr(),
                47,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/api/v8-array-buffer-unittest.cc".as_ptr(),
                47,
            ),
            unique_ptr_1c99::release({
                *t_4.p() = make_unique_d3be();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ArrayBufferTest_BackingStoreByteSpan_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferTest_TryAllocateAndPartiallyCommitMemoryNullIsolate_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferTest_TryAllocateAndPartiallyCommitMemoryNullIsolate_Test_vtable {
    pub destroy: unsafe fn(*mut ArrayBufferTest_TryAllocateAndPartiallyCommitMemoryNullIsolate_Test),
    pub delete: unsafe fn(*mut ArrayBufferTest_TryAllocateAndPartiallyCommitMemoryNullIsolate_Test),
    pub SetUp: unsafe fn(*mut ArrayBufferTest_TryAllocateAndPartiallyCommitMemoryNullIsolate_Test),
    pub TearDown: unsafe fn(*mut ArrayBufferTest_TryAllocateAndPartiallyCommitMemoryNullIsolate_Test),
    pub TestBody: unsafe fn(*mut ArrayBufferTest_TryAllocateAndPartiallyCommitMemoryNullIsolate_Test),
    pub Setup: unsafe fn(
        *mut ArrayBufferTest_TryAllocateAndPartiallyCommitMemoryNullIsolate_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ArrayBufferTest_TryAllocateAndPartiallyCommitMemoryNullIsolate_Test_VTABLE: rt::Const<(
    rt::VTable<ArrayBufferTest_TryAllocateAndPartiallyCommitMemoryNullIsolate_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ArrayBufferTest_TryAllocateAndPartiallyCommitMemoryNullIsolate_Test_vtable {
        destroy: ArrayBufferTest_TryAllocateAndPartiallyCommitMemoryNullIsolate_Test::dtor,
        delete: |p0| unsafe {
            ArrayBufferTest_TryAllocateAndPartiallyCommitMemoryNullIsolate_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ArrayBufferTest_TryAllocateAndPartiallyCommitMemoryNullIsolate_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ArrayBufferTest_TryAllocateAndPartiallyCommitMemoryNullIsolate_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const ArrayBufferTest_TryAllocateAndPartiallyCommitMemoryNullIsolate_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let page_size = AllocatePageSize();
        let max_pages: usize = rt::div(usize::MAX, page_size);
        let max_byte_length: usize = max_pages.wrapping_mul(page_size);
        let mut backing_store = crate::src::objects::backing_store::BackingStore::TryAllocateAndPartiallyCommitMemory(
            std::ptr::null_mut::<Isolate>(),
            0,
            max_byte_length,
            page_size,
            0,
            max_pages,
            wasm_memory_flag::kNotWasm,
            SharedFlag::base_new_bool_ref_758fd(false),
            HasGuardRegions::new(false),
        );
        let _backing_store = rt::guard(&raw mut backing_store);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_5c13(
                &raw mut gtest_ar,
                c"backing_store".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const backing_store,
                &std::ptr::null_mut::<rt::c_void>(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-array-buffer-unittest.cc".as_ptr(),
                        74,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static ArrayBufferTest_TryAllocateAndPartiallyCommitMemoryNullIsolate_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ArrayBufferTest_TryAllocateAndPartiallyCommitMemoryNullIsolate_Test_test_info_() {
    *ArrayBufferTest_TryAllocateAndPartiallyCommitMemoryNullIsolate_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_178b);
        string::ctor_0(t_1.p(), c"ArrayBufferTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TryAllocateAndPartiallyCommitMemoryNullIsolate".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/api/v8-array-buffer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    66,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/api/v8-array-buffer-unittest.cc".as_ptr(),
                66,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/api/v8-array-buffer-unittest.cc".as_ptr(),
                66,
            ),
            unique_ptr_178b::release({
                *t_4.p() = make_unique_c2ee();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ArrayBufferTest_TryAllocateAndPartiallyCommitMemoryNullIsolate_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}
