// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/grow-memory-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    make_unique_T_712, unique_ptr_554f, unique_ptr_6f87, unique_ptr_82ab, unique_ptr_const_i8_array,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::initializer_list::initializer_list;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::opaque::SharedFlagTag;
use crate::src::base::logging::{
    CmpEQImpl_i32_usize, V8_Fatal, base_CmpEQImpl_T_T_424_52daf, base_CmpEQImpl_i32_T_443_64a3b,
};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::base_Vector_d161b;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, HandleScope};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::objects::backing_store::grow_mode;
use crate::src::objects::js_array_buffer::JSArrayBuffer;
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::wasm::wasm_module::address_type;
use crate::src::wasm::wasm_module_builder::{WasmFunctionBuilder, WasmModuleBuilder, ZoneBuffer};
use crate::src::wasm::wasm_objects::{WasmInstanceObject, WasmMemoryObject, WasmTrustedInstanceData};
use crate::src::wasm::wasm_opcodes::{kExprDrop, kExprEnd, kExprI32Const, kExprMemoryGrow, kExprMemorySize};
use crate::src::wasm::wasm_result::ErrorThrower;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::test_::common::copies::src::base::vector::VectorOf_ZoneBuffer_ref;
use crate::test_::common::wasm::test_signatures::TestSignatures;
use crate::test_::common::wasm::wasm_module_runner::{CallWasmFunctionForTesting, CompileAndInstantiateForTesting};
use crate::test_::unittests::copies::src::base::logging::CmpNEImpl_1dff;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_WasmExecutionTestBase;
use crate::test_::unittests::wasm::manually_externalized_buffer::ManuallyExternalizedBuffer;
use crate::test_::unittests::wasm::wasm_runner::WasmExecutionTestBase;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

pub unsafe fn ExportAsMain(f: *mut WasmFunctionBuilder) {
    WasmModuleBuilder::AddExport(
        WasmFunctionBuilder::builder(f),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"main".as_ptr(),
            __size_: 4,
            _of: std::marker::PhantomData,
        },
        f,
    );
}

pub unsafe fn Cleanup(isolate: *mut Isolate) {
    // By sending a low memory notifications, we will try hard to collect all
    // garbage and will therefore also invoke all weak callbacks of actually
    // unreachable persistent handles.
    crate::include::v8_isolate::Isolate::LowMemoryNotification(isolate as *mut crate::include::v8_isolate::Isolate);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowMemoryTest_GrowMemDetaches_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowMemoryTest_GrowMemDetaches_Test_vtable {
    pub destroy: unsafe fn(*mut GrowMemoryTest_GrowMemDetaches_Test),
    pub delete: unsafe fn(*mut GrowMemoryTest_GrowMemDetaches_Test),
    pub SetUp: unsafe fn(*mut GrowMemoryTest_GrowMemDetaches_Test),
    pub TearDown: unsafe fn(*mut GrowMemoryTest_GrowMemDetaches_Test),
    pub TestBody: unsafe fn(*mut GrowMemoryTest_GrowMemDetaches_Test),
    pub Setup: unsafe fn(*mut GrowMemoryTest_GrowMemDetaches_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GrowMemoryTest_GrowMemDetaches_Test_VTABLE: rt::Const<(
    rt::VTable<GrowMemoryTest_GrowMemDetaches_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GrowMemoryTest_GrowMemDetaches_Test_vtable {
        destroy: GrowMemoryTest_GrowMemDetaches_Test::dtor,
        delete: |p0| unsafe {
            GrowMemoryTest_GrowMemDetaches_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GrowMemoryTest_GrowMemDetaches_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GrowMemoryTest_GrowMemDetaches_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const GrowMemoryTest_GrowMemDetaches_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let isolate = WasmExecutionTestBase::InitIsolateOnce();
            let _scope = rt::scoped(HandleScope::new(isolate));
            let memory_object = WasmMemoryObject::New(
                isolate,
                16,
                100,
                StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                address_type::kI32,
                MaybeDirectHandle::<Map>::new(),
            )
            .ToHandleChecked();
            let buffer = WasmMemoryObject::GetArrayBuffer(isolate, memory_object);
            let result = WasmMemoryObject::Grow(isolate, memory_object, 0, grow_mode::kGrowBy);
            let _cmp = base_CmpEQImpl_T_T_424_52daf(16, result);
            rt::check!(_cmp, V8_Fatal, c"16 == result");
            let _cmp = CmpNEImpl_1dff(
                buffer.internal_op_deref_const_6bcd5(),
                WasmMemoryObject::array_buffer(memory_object.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            );
            rt::check!(_cmp, V8_Fatal, c"*buffer != memory_object->array_buffer()");
            rt::check!(
                JSArrayBuffer::was_detached(buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                V8_Fatal,
                c"buffer->was_detached()"
            );
        }
        Cleanup(WasmExecutionTestBase::InitIsolateOnce());
    }
}

pub static GrowMemoryTest_GrowMemDetaches_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_GrowMemoryTest_GrowMemDetaches_Test_test_info_() {
    *GrowMemoryTest_GrowMemDetaches_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_82ab);
        <basic_string<i8>>::ctor_0(t_1.p(), c"GrowMemoryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GrowMemDetaches".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/grow-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    37,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/grow-memory-unittest.cc".as_ptr(),
                37,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/grow-memory-unittest.cc".as_ptr(),
                37,
            ),
            unique_ptr_82ab::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<GrowMemoryTest_GrowMemDetaches_Test>>(TestFactoryImpl::<
                        GrowMemoryTest_GrowMemDetaches_Test,
                    >::internal_new_5dfe1(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GrowMemoryTest_GrowMemDetaches_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowMemoryTest_Externalized_GrowMemMemSize_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowMemoryTest_Externalized_GrowMemMemSize_Test_vtable {
    pub destroy: unsafe fn(*mut GrowMemoryTest_Externalized_GrowMemMemSize_Test),
    pub delete: unsafe fn(*mut GrowMemoryTest_Externalized_GrowMemMemSize_Test),
    pub SetUp: unsafe fn(*mut GrowMemoryTest_Externalized_GrowMemMemSize_Test),
    pub TearDown: unsafe fn(*mut GrowMemoryTest_Externalized_GrowMemMemSize_Test),
    pub TestBody: unsafe fn(*mut GrowMemoryTest_Externalized_GrowMemMemSize_Test),
    pub Setup:
        unsafe fn(*mut GrowMemoryTest_Externalized_GrowMemMemSize_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GrowMemoryTest_Externalized_GrowMemMemSize_Test_VTABLE: rt::Const<(
    rt::VTable<GrowMemoryTest_Externalized_GrowMemMemSize_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GrowMemoryTest_Externalized_GrowMemMemSize_Test_vtable {
        destroy: GrowMemoryTest_Externalized_GrowMemMemSize_Test::dtor,
        delete: |p0| unsafe {
            GrowMemoryTest_Externalized_GrowMemMemSize_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GrowMemoryTest_Externalized_GrowMemMemSize_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GrowMemoryTest_Externalized_GrowMemMemSize_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const GrowMemoryTest_Externalized_GrowMemMemSize_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let isolate = WasmExecutionTestBase::InitIsolateOnce();
            let _scope = rt::scoped(HandleScope::new(isolate));
            let memory_object = WasmMemoryObject::New(
                isolate,
                16,
                100,
                StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                address_type::kI32,
                MaybeDirectHandle::<Map>::new(),
            )
            .ToHandleChecked();
            let mut external =
                ManuallyExternalizedBuffer::new(WasmMemoryObject::GetArrayBuffer(isolate, memory_object));
            let _external = rt::guard(&raw mut external);
            let result = WasmMemoryObject::Grow(isolate, memory_object, 0, grow_mode::kGrowBy);
            let _cmp = base_CmpEQImpl_T_T_424_52daf(16, result);
            rt::check!(_cmp, V8_Fatal, c"16 == result");
            let _cmp = CmpNEImpl_1dff(
                external.buffer_.internal_op_deref_const_6bcd5(),
                WasmMemoryObject::array_buffer(memory_object.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            );
            rt::check!(_cmp, V8_Fatal, c"*external.buffer_ != memory_object->array_buffer()");
            rt::check!(
                JSArrayBuffer::was_detached(external.buffer_.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                V8_Fatal,
                c"external.buffer_->was_detached()"
            );
        }
        Cleanup(WasmExecutionTestBase::InitIsolateOnce());
    }
}

pub static GrowMemoryTest_Externalized_GrowMemMemSize_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_GrowMemoryTest_Externalized_GrowMemMemSize_Test_test_info_() {
    *GrowMemoryTest_Externalized_GrowMemMemSize_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_554f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"GrowMemoryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Externalized_GrowMemMemSize".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/grow-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    55,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/grow-memory-unittest.cc".as_ptr(),
                55,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/grow-memory-unittest.cc".as_ptr(),
                55,
            ),
            unique_ptr_554f::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<GrowMemoryTest_Externalized_GrowMemMemSize_Test>>(
                    TestFactoryImpl::<GrowMemoryTest_Externalized_GrowMemMemSize_Test>::internal_new_6268f(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GrowMemoryTest_Externalized_GrowMemMemSize_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowMemoryTest_Run_WasmModule_Buffer_Externalized_GrowMem_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowMemoryTest_Run_WasmModule_Buffer_Externalized_GrowMem_Test_vtable {
    pub destroy: unsafe fn(*mut GrowMemoryTest_Run_WasmModule_Buffer_Externalized_GrowMem_Test),
    pub delete: unsafe fn(*mut GrowMemoryTest_Run_WasmModule_Buffer_Externalized_GrowMem_Test),
    pub SetUp: unsafe fn(*mut GrowMemoryTest_Run_WasmModule_Buffer_Externalized_GrowMem_Test),
    pub TearDown: unsafe fn(*mut GrowMemoryTest_Run_WasmModule_Buffer_Externalized_GrowMem_Test),
    pub TestBody: unsafe fn(*mut GrowMemoryTest_Run_WasmModule_Buffer_Externalized_GrowMem_Test),
    pub Setup: unsafe fn(
        *mut GrowMemoryTest_Run_WasmModule_Buffer_Externalized_GrowMem_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GrowMemoryTest_Run_WasmModule_Buffer_Externalized_GrowMem_Test_VTABLE: rt::Const<(
    rt::VTable<GrowMemoryTest_Run_WasmModule_Buffer_Externalized_GrowMem_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GrowMemoryTest_Run_WasmModule_Buffer_Externalized_GrowMem_Test_vtable {
        destroy: GrowMemoryTest_Run_WasmModule_Buffer_Externalized_GrowMem_Test::dtor,
        delete: |p0| unsafe {
            GrowMemoryTest_Run_WasmModule_Buffer_Externalized_GrowMem_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GrowMemoryTest_Run_WasmModule_Buffer_Externalized_GrowMem_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GrowMemoryTest_Run_WasmModule_Buffer_Externalized_GrowMem_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const GrowMemoryTest_Run_WasmModule_Buffer_Externalized_GrowMem_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let isolate = WasmExecutionTestBase::InitIsolateOnce();
            let _scope = rt::scoped(HandleScope::new(isolate));
            let sigs = rt::room!(TestSignatures);
            rt::local!(allocator, AccountingAllocator);
            AccountingAllocator::ctor(allocator);
            let _allocator = rt::guard(allocator);
            rt::local!(zone, Zone);
            Zone::ctor(zone, allocator, c"TestBody".as_ptr());
            let _zone = rt::guard(zone);
            let builder = Zone::New_WasmModuleBuilder(zone, zone);
            WasmModuleBuilder::AddMemory(builder, 16);
            let f = WasmModuleBuilder::AddFunction(builder, TestSignatures::i_v());
            ExportAsMain(f);
            WasmFunctionBuilder::EmitCode(
                f,
                initializer_list::<u8> {
                    __begin_: &[
                        kExprI32Const as u8,
                        6 & (1u8 << 7).wrapping_sub(1),
                        kExprMemoryGrow as u8,
                        0,
                        kExprDrop as u8,
                        kExprMemorySize as u8,
                        0,
                        kExprEnd as u8,
                    ] as *const [u8; 8] as *const u8,
                    __size_: 8,
                },
            );
            let mut buffer = ZoneBuffer::new(zone, ZoneBuffer::kInitialSize);
            WasmModuleBuilder::WriteTo(builder, &raw mut buffer);
            rt::local!(thrower, ErrorThrower);
            ErrorThrower::ctor(thrower, isolate, c"Test".as_ptr());
            let _thrower = rt::guard(thrower);
            let instance = CompileAndInstantiateForTesting(
                isolate,
                thrower,
                VectorOf_ZoneBuffer_ref(&raw mut buffer).to_Vector_const_u8_u8(),
            )
            .ToHandleChecked();
            let memory_object = DirectHandle::<WasmMemoryObject>::internal_new_T_Isolate_ptr_439a9(
                WasmTrustedInstanceData::memory_object(
                    WasmInstanceObject::trusted_data(
                        instance.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        IsolateForSandbox::new_Isolate(isolate),
                    )
                    .op_arrow(),
                    0,
                ),
                isolate,
            );
            // Fake the Embedder flow by externalizing the array buffer.
            let mut external1 =
                ManuallyExternalizedBuffer::new(WasmMemoryObject::GetArrayBuffer(isolate, memory_object));
            let _external1 = rt::guard(&raw mut external1);
            // Grow using the API.
            let mut result = WasmMemoryObject::Grow(isolate, memory_object, 4, grow_mode::kGrowBy) as u32;
            let _cmp = base_CmpEQImpl_i32_T_443_64a3b(16, result);
            rt::check!(_cmp, V8_Fatal, c"16 == result");
            // growing always detaches
            rt::check!(
                JSArrayBuffer::was_detached(external1.buffer_.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                V8_Fatal,
                c"external1.buffer_->was_detached()"
            );
            let _cmp = CmpEQImpl_i32_usize(
                0,
                JSArrayBuffer::byte_length(external1.buffer_.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            );
            rt::check!(_cmp, V8_Fatal, c"0 == external1.buffer_->byte_length()");
            let _cmp = CmpNEImpl_1dff(
                external1.buffer_.internal_op_deref_const_6bcd5(),
                WasmMemoryObject::array_buffer(memory_object.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            );
            rt::check!(_cmp, V8_Fatal, c"*external1.buffer_ != memory_object->array_buffer()");
            // Fake the Embedder flow by externalizing the array buffer.
            let mut external2 =
                ManuallyExternalizedBuffer::new(WasmMemoryObject::GetArrayBuffer(isolate, memory_object));
            let _external2 = rt::guard(&raw mut external2);
            // Grow using an internal Wasm bytecode.
            result = CallWasmFunctionForTesting(
                isolate,
                instance,
                c"main".as_ptr(),
                base_Vector_d161b::<DirectHandle<Object>>::new(),
                std::ptr::null_mut::<unique_ptr_const_i8_array>(),
            ) as u32;
            let _cmp = base_CmpEQImpl_i32_T_443_64a3b(26, result);
            rt::check!(_cmp, V8_Fatal, c"26 == result");
            // growing always detaches
            rt::check!(
                JSArrayBuffer::was_detached(external2.buffer_.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                V8_Fatal,
                c"external2.buffer_->was_detached()"
            );
            let _cmp = CmpEQImpl_i32_usize(
                0,
                JSArrayBuffer::byte_length(external2.buffer_.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            );
            rt::check!(_cmp, V8_Fatal, c"0 == external2.buffer_->byte_length()");
            let _cmp = CmpNEImpl_1dff(
                external2.buffer_.internal_op_deref_const_6bcd5(),
                WasmMemoryObject::array_buffer(memory_object.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            );
            rt::check!(_cmp, V8_Fatal, c"*external2.buffer_ != memory_object->array_buffer()");
        }
        Cleanup(WasmExecutionTestBase::InitIsolateOnce());
    }
}

pub static GrowMemoryTest_Run_WasmModule_Buffer_Externalized_GrowMem_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_GrowMemoryTest_Run_WasmModule_Buffer_Externalized_GrowMem_Test_test_info_() {
    *GrowMemoryTest_Run_WasmModule_Buffer_Externalized_GrowMem_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6f87);
        <basic_string<i8>>::ctor_0(t_1.p(), c"GrowMemoryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Run_WasmModule_Buffer_Externalized_GrowMem".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/grow-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    73,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/grow-memory-unittest.cc".as_ptr(),
                73,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/grow-memory-unittest.cc".as_ptr(),
                73,
            ),
            unique_ptr_6f87::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<GrowMemoryTest_Run_WasmModule_Buffer_Externalized_GrowMem_Test>,
                >(TestFactoryImpl::<
                    GrowMemoryTest_Run_WasmModule_Buffer_Externalized_GrowMem_Test,
                >::internal_new_5ce74());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GrowMemoryTest_Run_WasmModule_Buffer_Externalized_GrowMem_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}
