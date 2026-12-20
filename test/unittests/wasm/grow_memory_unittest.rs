// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/grow-memory-unittest.cc

use crate::include::v8_isolate;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    UniquePtrArray_2, UniquePtrGrowMemoryTestExternalizedGrowMemMemSizeTest,
    UniquePtrGrowMemoryTestGrowMemDetachesTest, UniquePtrGrowMemoryTestRunWasmModuleBufferExternalizedGrowMemTest,
    allocator, make_unique,
};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::base::logging::{check, check_eq, cmp_eq_impl_i32_2, cmp_eq_impl_i32_usize, v8_fatal};
use crate::src::base::strong_alias::SharedFlag;
use crate::src::base::vector::{ConstVector, Vector, vector_of_ref};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, HandleScope};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::objects::backing_store::GrowMode;
use crate::src::objects::js_array_buffer::JSArrayBuffer;
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::wasm::wasm_module::AddressType;
use crate::src::wasm::wasm_module_builder::{WasmFunctionBuilder, WasmModuleBuilder, ZoneBuffer};
use crate::src::wasm::wasm_objects::{WasmInstanceObject, WasmMemoryObject, WasmTrustedInstanceData};
use crate::src::wasm::wasm_opcodes::{EXPR_DROP, EXPR_END, EXPR_I32_CONST, EXPR_MEMORY_GROW, EXPR_MEMORY_SIZE};
use crate::src::wasm::wasm_result::ErrorThrower;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::test_::common::wasm::test_signatures::TestSignatures;
use crate::test_::common::wasm::wasm_module_runner::{call_wasm_function_for_testing, compile_and_instantiate_for_testing};
use crate::test_::unittests::copies::src::base::logging::cmp_ne_impl_js_array_buffer;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_wasm_execution_test_base;
use crate::test_::unittests::wasm::manually_externalized_buffer::ManuallyExternalizedBuffer;
use crate::test_::unittests::wasm::wasm_runner::WasmExecutionTestBase;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

pub unsafe fn export_as_main(f: *mut WasmFunctionBuilder) {
    WasmModuleBuilder::add_export(WasmFunctionBuilder::builder(f), string_view::of(c"main"), f);
}

pub unsafe fn cleanup(isolate: *mut Isolate) {
    // By sending a low memory notifications, we will try hard to collect all
    // garbage and will therefore also invoke all weak callbacks of actually
    // unreachable persistent handles.
    v8_isolate::Isolate::low_memory_notification(isolate as *mut v8_isolate::Isolate);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowMemoryTestGrowMemDetachesTest {
    pub base: WasmExecutionTestBase,
}

impl GrowMemoryTestGrowMemDetachesTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let isolate = WasmExecutionTestBase::init_isolate_once();
            let _scope = rt::scoped(HandleScope::new(isolate));
            let memory_object = WasmMemoryObject::make_i32(
                isolate,
                16,
                100,
                SharedFlag::new(false),
                AddressType::I32,
                MaybeDirectHandle::<Map>::new(),
            )
            .to_handle_checked();
            let buffer = WasmMemoryObject::get_array_buffer(isolate, memory_object);
            let result = WasmMemoryObject::grow(isolate, memory_object, 0, GrowMode::GrowBy);
            check_eq!(16, result, c"16 == result");
            let _cmp = cmp_ne_impl_js_array_buffer(
                buffer.deref(),
                WasmMemoryObject::array_buffer(memory_object.arrow().arrow().arrow()),
            );
            rt::check!(_cmp, v8_fatal, c"*buffer != memory_object->array_buffer()");
            check!(JSArrayBuffer::was_detached(buffer.arrow().arrow().arrow()), c"buffer->was_detached()");
        }
        cleanup(WasmExecutionTestBase::init_isolate_once());
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"GrowMemoryTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"GrowMemDetaches".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/wasm/grow-memory-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                37,
            ))
            .0,
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/grow-memory-unittest.cc".as_ptr(),
                37,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/grow-memory-unittest.cc".as_ptr(),
                37,
            ),
            UniquePtrGrowMemoryTestGrowMemDetachesTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<GrowMemoryTestGrowMemDetachesTest>,
                    UniquePtrGrowMemoryTestGrowMemDetachesTest,
                >(
                    TestFactoryImpl::<GrowMemoryTestGrowMemDetachesTest>::new_grow_memory_test_grow_mem_detaches_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl GrowMemoryTestGrowMemDetachesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) = rt::table!(GROW_MEMORY_TEST_GROW_MEM_DETACHES_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowMemoryTestGrowMemDetachesTestVtable {
    pub destroy: unsafe fn(*mut GrowMemoryTestGrowMemDetachesTest),
    pub delete: unsafe fn(*mut GrowMemoryTestGrowMemDetachesTest),
    pub set_up: unsafe fn(*mut GrowMemoryTestGrowMemDetachesTest),
    pub tear_down: unsafe fn(*mut GrowMemoryTestGrowMemDetachesTest),
    pub test_body: unsafe fn(*mut GrowMemoryTestGrowMemDetachesTest),
    pub setup: unsafe fn(*mut GrowMemoryTestGrowMemDetachesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GROW_MEMORY_TEST_GROW_MEM_DETACHES_TEST_VTABLE: rt::Const<(
    rt::VTable<GrowMemoryTestGrowMemDetachesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GrowMemoryTestGrowMemDetachesTestVtable {
        destroy: GrowMemoryTestGrowMemDetachesTest::destroy,
        delete: |p0| unsafe {
            GrowMemoryTestGrowMemDetachesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GrowMemoryTestGrowMemDetachesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowMemoryTestExternalizedGrowMemMemSizeTest {
    pub base: WasmExecutionTestBase,
}

impl GrowMemoryTestExternalizedGrowMemMemSizeTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let isolate = WasmExecutionTestBase::init_isolate_once();
            let _scope = rt::scoped(HandleScope::new(isolate));
            let memory_object = WasmMemoryObject::make_i32(
                isolate,
                16,
                100,
                SharedFlag::new(false),
                AddressType::I32,
                MaybeDirectHandle::<Map>::new(),
            )
            .to_handle_checked();
            rt::scoped!(
                ManuallyExternalizedBuffer,
                external = ManuallyExternalizedBuffer::new(WasmMemoryObject::get_array_buffer(isolate, memory_object))
            );
            let result = WasmMemoryObject::grow(isolate, memory_object, 0, GrowMode::GrowBy);
            check_eq!(16, result, c"16 == result");
            let _cmp = cmp_ne_impl_js_array_buffer(
                external.buffer.deref(),
                WasmMemoryObject::array_buffer(memory_object.arrow().arrow().arrow()),
            );
            rt::check!(_cmp, v8_fatal, c"*external.buffer_ != memory_object->array_buffer()");
            check!(
                JSArrayBuffer::was_detached(external.buffer.arrow().arrow().arrow()),
                c"external.buffer_->was_detached()"
            );
        }
        cleanup(WasmExecutionTestBase::init_isolate_once());
    }
}

pub static GROW_MEMORY_TEST_EXTERNALIZED_GROW_MEM_MEM_SIZE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_grow_memory_test_externalized_grow_mem_mem_size_test_test_info() {
    *GROW_MEMORY_TEST_EXTERNALIZED_GROW_MEM_MEM_SIZE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"GrowMemoryTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"Externalized_GrowMemMemSize".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/grow-memory-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 55)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/grow-memory-unittest.cc".as_ptr(), 55), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/grow-memory-unittest.cc".as_ptr(), 55), UniquePtrGrowMemoryTestExternalizedGrowMemMemSizeTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<GrowMemoryTestExternalizedGrowMemMemSizeTest>, UniquePtrGrowMemoryTestExternalizedGrowMemMemSizeTest>(TestFactoryImpl::<GrowMemoryTestExternalizedGrowMemMemSizeTest>::new_grow_memory_test_externalized_grow_mem_mem_size_test())).0) as *mut TestFactoryBase)
    };
}

impl GrowMemoryTestExternalizedGrowMemMemSizeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) = rt::table!(GROW_MEMORY_TEST_EXTERNALIZED_GROW_MEM_MEM_SIZE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowMemoryTestExternalizedGrowMemMemSizeTestVtable {
    pub destroy: unsafe fn(*mut GrowMemoryTestExternalizedGrowMemMemSizeTest),
    pub delete: unsafe fn(*mut GrowMemoryTestExternalizedGrowMemMemSizeTest),
    pub set_up: unsafe fn(*mut GrowMemoryTestExternalizedGrowMemMemSizeTest),
    pub tear_down: unsafe fn(*mut GrowMemoryTestExternalizedGrowMemMemSizeTest),
    pub test_body: unsafe fn(*mut GrowMemoryTestExternalizedGrowMemMemSizeTest),
    pub setup: unsafe fn(*mut GrowMemoryTestExternalizedGrowMemMemSizeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GROW_MEMORY_TEST_EXTERNALIZED_GROW_MEM_MEM_SIZE_TEST_VTABLE: rt::Const<(
    rt::VTable<GrowMemoryTestExternalizedGrowMemMemSizeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GrowMemoryTestExternalizedGrowMemMemSizeTestVtable {
        destroy: GrowMemoryTestExternalizedGrowMemMemSizeTest::destroy,
        delete: |p0| unsafe {
            GrowMemoryTestExternalizedGrowMemMemSizeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GrowMemoryTestExternalizedGrowMemMemSizeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowMemoryTestRunWasmModuleBufferExternalizedGrowMemTest {
    pub base: WasmExecutionTestBase,
}

impl GrowMemoryTestRunWasmModuleBufferExternalizedGrowMemTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let isolate = WasmExecutionTestBase::init_isolate_once();
            let _scope = rt::scoped(HandleScope::new(isolate));
            let sigs = rt::room!(TestSignatures);
            rt::object!(allocator = AccountingAllocator::construct());
            rt::object!(zone = Zone::construct(allocator, c"TestBody".as_ptr()));
            let builder = Zone::make_zone::<WasmModuleBuilder>(zone, zone);
            WasmModuleBuilder::add_memory(builder, 16);
            let f = WasmModuleBuilder::add_function(builder, TestSignatures::i_v());
            export_as_main(f);
            WasmFunctionBuilder::emit_code(
                f,
                initializer_list::of(&[
                    EXPR_I32_CONST as u8,
                    6 & (1u8 << 7).wrapping_sub(1),
                    EXPR_MEMORY_GROW as u8,
                    0,
                    EXPR_DROP as u8,
                    EXPR_MEMORY_SIZE as u8,
                    0,
                    EXPR_END as u8,
                ]),
            );
            let mut buffer = ZoneBuffer::new(zone, ZoneBuffer::INITIAL_SIZE);
            WasmModuleBuilder::write_to(builder, &raw mut buffer);
            rt::scoped!(ErrorThrower, thrower = ErrorThrower::new(isolate, c"Test".as_ptr()));
            let instance = compile_and_instantiate_for_testing(
                isolate,
                &raw mut thrower,
                vector_of_ref::<ZoneBuffer, Vector<u8>, *mut u8>(&raw mut buffer).to_u8_vector(),
            )
            .to_handle_checked();
            let memory_object = DirectHandle::<WasmMemoryObject>::with_object(
                WasmTrustedInstanceData::memory_object(
                    WasmInstanceObject::trusted_data(
                        instance.arrow().arrow().arrow(),
                        IsolateForSandbox::new::<Isolate>(isolate),
                    )
                    .arrow(),
                    0,
                ),
                isolate,
            );
            // Fake the Embedder flow by externalizing the array buffer.
            rt::scoped!(
                ManuallyExternalizedBuffer,
                external1 = ManuallyExternalizedBuffer::new(WasmMemoryObject::get_array_buffer(isolate, memory_object))
            );
            // Grow using the API.
            let mut result = WasmMemoryObject::grow(isolate, memory_object, 4, GrowMode::GrowBy) as u32;
            let _cmp = cmp_eq_impl_i32_2(16, result);
            rt::check!(_cmp, v8_fatal, c"16 == result");
            // growing always detaches
            rt::check!(
                JSArrayBuffer::was_detached(external1.buffer.arrow().arrow().arrow()),
                v8_fatal,
                c"external1.buffer_->was_detached()"
            );
            let _cmp = cmp_eq_impl_i32_usize(0, JSArrayBuffer::byte_length(external1.buffer.arrow().arrow().arrow()));
            rt::check!(_cmp, v8_fatal, c"0 == external1.buffer_->byte_length()");
            let _cmp = cmp_ne_impl_js_array_buffer(
                external1.buffer.deref(),
                WasmMemoryObject::array_buffer(memory_object.arrow().arrow().arrow()),
            );
            rt::check!(_cmp, v8_fatal, c"*external1.buffer_ != memory_object->array_buffer()");
            // Fake the Embedder flow by externalizing the array buffer.
            rt::scoped!(
                ManuallyExternalizedBuffer,
                external2 = ManuallyExternalizedBuffer::new(WasmMemoryObject::get_array_buffer(isolate, memory_object))
            );
            // Grow using an internal Wasm bytecode.
            result = call_wasm_function_for_testing(
                isolate,
                instance,
                c"main".as_ptr(),
                ConstVector::<DirectHandle<Object>>::new(),
                std::ptr::null_mut::<UniquePtrArray_2<[i8; 0], *const i8>>(),
            ) as u32;
            let _cmp = cmp_eq_impl_i32_2(26, result);
            rt::check!(_cmp, v8_fatal, c"26 == result");
            // growing always detaches
            rt::check!(
                JSArrayBuffer::was_detached(external2.buffer.arrow().arrow().arrow()),
                v8_fatal,
                c"external2.buffer_->was_detached()"
            );
            let _cmp = cmp_eq_impl_i32_usize(0, JSArrayBuffer::byte_length(external2.buffer.arrow().arrow().arrow()));
            rt::check!(_cmp, v8_fatal, c"0 == external2.buffer_->byte_length()");
            let _cmp = cmp_ne_impl_js_array_buffer(
                external2.buffer.deref(),
                WasmMemoryObject::array_buffer(memory_object.arrow().arrow().arrow()),
            );
            rt::check!(_cmp, v8_fatal, c"*external2.buffer_ != memory_object->array_buffer()");
        }
        cleanup(WasmExecutionTestBase::init_isolate_once());
    }
}

pub static GROW_MEMORY_TEST_RUN_WASM_MODULE_BUFFER_EXTERNALIZED_GROW_MEM_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_grow_memory_test_run_wasm_module_buffer_externalized_grow_mem_test_test_info() {
    *GROW_MEMORY_TEST_RUN_WASM_MODULE_BUFFER_EXTERNALIZED_GROW_MEM_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"GrowMemoryTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"Run_WasmModule_Buffer_Externalized_GrowMem".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/grow-memory-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 73)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/grow-memory-unittest.cc".as_ptr(), 73), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/grow-memory-unittest.cc".as_ptr(), 73), UniquePtrGrowMemoryTestRunWasmModuleBufferExternalizedGrowMemTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<GrowMemoryTestRunWasmModuleBufferExternalizedGrowMemTest>, UniquePtrGrowMemoryTestRunWasmModuleBufferExternalizedGrowMemTest>(TestFactoryImpl::<GrowMemoryTestRunWasmModuleBufferExternalizedGrowMemTest>::new_grow_memory_test_run_wasm_module_buffer_externalized_grow_mem_test())).0) as *mut TestFactoryBase)
    };
}

impl GrowMemoryTestRunWasmModuleBufferExternalizedGrowMemTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(GROW_MEMORY_TEST_RUN_WASM_MODULE_BUFFER_EXTERNALIZED_GROW_MEM_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowMemoryTestRunWasmModuleBufferExternalizedGrowMemTestVtable {
    pub destroy: unsafe fn(*mut GrowMemoryTestRunWasmModuleBufferExternalizedGrowMemTest),
    pub delete: unsafe fn(*mut GrowMemoryTestRunWasmModuleBufferExternalizedGrowMemTest),
    pub set_up: unsafe fn(*mut GrowMemoryTestRunWasmModuleBufferExternalizedGrowMemTest),
    pub tear_down: unsafe fn(*mut GrowMemoryTestRunWasmModuleBufferExternalizedGrowMemTest),
    pub test_body: unsafe fn(*mut GrowMemoryTestRunWasmModuleBufferExternalizedGrowMemTest),
    pub setup:
        unsafe fn(*mut GrowMemoryTestRunWasmModuleBufferExternalizedGrowMemTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GROW_MEMORY_TEST_RUN_WASM_MODULE_BUFFER_EXTERNALIZED_GROW_MEM_TEST_VTABLE: rt::Const<(
    rt::VTable<GrowMemoryTestRunWasmModuleBufferExternalizedGrowMemTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GrowMemoryTestRunWasmModuleBufferExternalizedGrowMemTestVtable {
        destroy: GrowMemoryTestRunWasmModuleBufferExternalizedGrowMemTest::destroy,
        delete: |p0| unsafe {
            GrowMemoryTestRunWasmModuleBufferExternalizedGrowMemTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GrowMemoryTestRunWasmModuleBufferExternalizedGrowMemTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
