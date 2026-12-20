// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/codegen/icache-unittest.cc

use crate::include::v8_internal::KB;
use crate::include::v8_platform::PageAllocatorPermission;
use crate::lib::memory::{
    UniquePtrICacheTestTestFlushICacheOfExecutableTest, UniquePtrICacheTestTestFlushICacheOfWritableAndExecutableTest,
    UniquePtrICacheTestTestFlushICacheOfWritableTest, UniquePtrTestingAssemblerBuffer, allocator, make_unique,
};
use crate::lib::string::basic_string;
use crate::opaque::CodeObjectRequiredTag;
use crate::src::base::logging::{check, cmp_eq_impl_i32, v8_fatal};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::codegen::code_desc::CodeDesc;
use crate::src::codegen::flush_instruction_cache::flush_instruction_cache_void;
use crate::src::codegen::x64::assembler_x64::{Assembler, Immediate};
use crate::src::codegen::x64::macro_assembler_x64::MacroAssembler;
use crate::src::codegen::x64::register_x64::{C_ARG_REGS, RAX, Register};
use crate::src::common::code_memory_access::RwxMemoryWriteScopeForTesting;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::simulator::GeneratedCodeI32I32_2;
use crate::src::handles::handles::HandleScope;
use crate::src::utils::allocation::{JitPermission, get_platform_page_allocator, set_permissions_void};
use crate::test_::common::assembler_tester::{AssemblerBufferWriteScope, TestingAssemblerBuffer, allocate_assembler_buffer};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_isolate_with_internal_isolate_mixin;
use crate::test_::unittests::test_utils::{
    WithInternalIsolateMixin, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
    WithIsolateScopeMixinVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolverTestWithIsolate, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

pub const NUM_INSTR: i32 = 100;

pub const NUM_ITERATIONS: i32 = 5;

pub const BUFFER_SIZE: i32 = 8 * KB;

pub unsafe fn flood_with_inc(isolate: *mut Isolate, buffer: *mut TestingAssemblerBuffer) {
    rt::object!(
        masm = MacroAssembler::construct(
            isolate,
            StrongAlias::<CodeObjectRequiredTag, bool>::from_move(true),
            TestingAssemblerBuffer::create_view(buffer)
        )
    );
    Assembler::movl::<Register, Register>(masm as *mut Assembler, RAX, (*C_ARG_REGS.p())[0]);
    for _ in 0..NUM_INSTR {
        Assembler::addl::<Register, Immediate>(masm as *mut Assembler, RAX, Immediate::new(1));
    }
    MacroAssembler::ret(masm);
    let mut desc = CodeDesc::new();
    Assembler::get_code_isolate(masm as *mut Assembler, isolate, &raw mut desc);
}

pub unsafe fn flood_with_nop(isolate: *mut Isolate, buffer: *mut TestingAssemblerBuffer) {
    rt::object!(
        masm = MacroAssembler::construct(
            isolate,
            StrongAlias::<CodeObjectRequiredTag, bool>::from_move(true),
            TestingAssemblerBuffer::create_view(buffer)
        )
    );
    Assembler::movl::<Register, Register>(masm as *mut Assembler, RAX, (*C_ARG_REGS.p())[0]);
    for _ in 0..NUM_INSTR {
        Assembler::nop(masm as *mut Assembler);
    }
    MacroAssembler::ret(masm);
    let mut desc = CodeDesc::new();
    Assembler::get_code_isolate(masm as *mut Assembler, isolate, &raw mut desc);
}

/// Order of operation for this test case:
///   exec -> perm(RW) -> patch -> flush -> perm(RX) -> exec
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ICacheTestTestFlushICacheOfWritableTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl ICacheTestTestFlushICacheOfWritableTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let _handles = rt::scoped(HandleScope::new(isolate));
        for _ in 0..NUM_ITERATIONS {
            rt::scoped!(
                UniquePtrTestingAssemblerBuffer,
                buffer = allocate_assembler_buffer(
                    BUFFER_SIZE as usize,
                    std::ptr::null_mut::<rt::c_void>(),
                    JitPermission::MapAsJittable
                )
            );
            // Allow calling the function from C++.
            let object = buffer.arrow() as *const TestingAssemblerBuffer;
            let mut f = GeneratedCodeI32I32_2::from_buffer(isolate, TestingAssemblerBuffer::start(object));
            {
                rt::object!(rw_buffer_scope = AssemblerBufferWriteScope::construct(buffer.deref()));
                flood_with_inc(isolate, buffer.get());
                let object_2 = buffer.arrow() as *const TestingAssemblerBuffer;
                flush_instruction_cache_void(TestingAssemblerBuffer::start(object_2) as *mut rt::c_void, {
                    let object_3 = buffer.arrow() as *const TestingAssemblerBuffer;
                    TestingAssemblerBuffer::size(object_3)
                }
                    as usize);
            }
            // Call into generated code.
            let _cmp = cmp_eq_impl_i32(23 + NUM_INSTR, GeneratedCodeI32I32_2::call(&raw mut f, 23));
            rt::check!(_cmp, v8_fatal, c"23 + kNumInstr == f.Call(23)");
            {
                rt::object!(rw_buffer_scope = AssemblerBufferWriteScope::construct(buffer.deref()));
                flood_with_nop(isolate, buffer.get());
                let object_2 = buffer.arrow() as *const TestingAssemblerBuffer;
                flush_instruction_cache_void(TestingAssemblerBuffer::start(object_2) as *mut rt::c_void, {
                    let object_3 = buffer.arrow() as *const TestingAssemblerBuffer;
                    TestingAssemblerBuffer::size(object_3)
                }
                    as usize);
            }
            // Call into generated code.
            let _cmp = cmp_eq_impl_i32(23, GeneratedCodeI32I32_2::call(&raw mut f, 23));
            rt::check!(_cmp, v8_fatal, c"23 == f.Call(23)");
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrICacheTestTestFlushICacheOfWritableTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ICacheTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TestFlushICacheOfWritable".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/codegen/icache-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    104,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/codegen/icache-unittest.cc".as_ptr(),
                104,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/codegen/icache-unittest.cc".as_ptr(),
                104,
            ),
            UniquePtrICacheTestTestFlushICacheOfWritableTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ICacheTestTestFlushICacheOfWritableTest>>(TestFactoryImplVtable::<ICacheTestTestFlushICacheOfWritableTest>::new_i_cache_test_test_flush_i_cache_of_writable_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ICacheTestTestFlushICacheOfWritableTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const I_CACHE_TEST_TEST_FLUSH_I_CACHE_OF_WRITABLE_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Order of operation for this test case:
        //   exec -> perm(RW) -> patch -> flush -> perm(RX) -> exec
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ICacheTestTestFlushICacheOfWritableTestVtable {
    pub destroy: unsafe fn(*mut ICacheTestTestFlushICacheOfWritableTest),
    pub delete: unsafe fn(*mut ICacheTestTestFlushICacheOfWritableTest),
    pub set_up: unsafe fn(*mut ICacheTestTestFlushICacheOfWritableTest),
    pub tear_down: unsafe fn(*mut ICacheTestTestFlushICacheOfWritableTest),
    pub test_body: unsafe fn(*mut ICacheTestTestFlushICacheOfWritableTest),
    pub setup: unsafe fn(*mut ICacheTestTestFlushICacheOfWritableTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static I_CACHE_TEST_TEST_FLUSH_I_CACHE_OF_WRITABLE_TEST_VTABLE: rt::Const<(
    rt::VTable<ICacheTestTestFlushICacheOfWritableTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ICacheTestTestFlushICacheOfWritableTestVtable {
        destroy: ICacheTestTestFlushICacheOfWritableTest::destroy,
        delete: |p0| unsafe {
            ICacheTestTestFlushICacheOfWritableTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ICacheTestTestFlushICacheOfWritableTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// Note that this order of operations is not supported on ARM32/64 because on
// some older ARM32/64 kernels there is a bug which causes an access error on
// cache flush instructions to trigger access error on non-writable memory.
// See https://bugs.chromium.org/p/v8/issues/detail?id=8157
//
// Also note that this requires {kBufferSize == 8 * KB} to reproduce.
//
// The order of operations in V8 is akin to {TestFlushICacheOfWritable} above.
// It is hence OK to disable the below test on some architectures. Only the
// above test case should remain enabled on all architectures.

/// Order of operation for this test case:
///   exec -> perm(RW) -> patch -> perm(RX) -> flush -> exec
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ICacheTestTestFlushICacheOfExecutableTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl ICacheTestTestFlushICacheOfExecutableTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let _handles = rt::scoped(HandleScope::new(isolate));
        for _ in 0..NUM_ITERATIONS {
            rt::scoped!(
                UniquePtrTestingAssemblerBuffer,
                buffer = allocate_assembler_buffer(
                    BUFFER_SIZE as usize,
                    std::ptr::null_mut::<rt::c_void>(),
                    JitPermission::MapAsJittable
                )
            );
            // Allow calling the function from C++.
            let object = buffer.arrow() as *const TestingAssemblerBuffer;
            let mut f = GeneratedCodeI32I32_2::from_buffer(isolate, TestingAssemblerBuffer::start(object));
            check!(set_permissions_void(get_platform_page_allocator(), {
                let object_2 = buffer.arrow() as *const TestingAssemblerBuffer;
                TestingAssemblerBuffer::start(object_2)
            } as *mut rt::c_void, {
                let object_2 = buffer.arrow() as *const TestingAssemblerBuffer;
                TestingAssemblerBuffer::size(object_2)
            } as usize, PageAllocatorPermission::ReadWrite), c"SetPermissions(GetPlatformPageAllocator(), buffer->start(), buffer->size(), v8::PageAllocator::kReadWrite)");
            flood_with_inc(isolate, buffer.get());
            check!(set_permissions_void(get_platform_page_allocator(), {
                let object_2 = buffer.arrow() as *const TestingAssemblerBuffer;
                TestingAssemblerBuffer::start(object_2)
            } as *mut rt::c_void, {
                let object_2 = buffer.arrow() as *const TestingAssemblerBuffer;
                TestingAssemblerBuffer::size(object_2)
            } as usize, PageAllocatorPermission::ReadExecute), c"SetPermissions(GetPlatformPageAllocator(), buffer->start(), buffer->size(), v8::PageAllocator::kReadExecute)");
            let object_2 = buffer.arrow() as *const TestingAssemblerBuffer;
            flush_instruction_cache_void(TestingAssemblerBuffer::start(object_2) as *mut rt::c_void, {
                let object_3 = buffer.arrow() as *const TestingAssemblerBuffer;
                TestingAssemblerBuffer::size(object_3)
            }
                as usize);
            // Call into generated code.
            let _cmp = cmp_eq_impl_i32(23 + NUM_INSTR, GeneratedCodeI32I32_2::call(&raw mut f, 23));
            rt::check!(_cmp, v8_fatal, c"23 + kNumInstr == f.Call(23)");
            check!(set_permissions_void(get_platform_page_allocator(), {
                let object_3 = buffer.arrow() as *const TestingAssemblerBuffer;
                TestingAssemblerBuffer::start(object_3)
            } as *mut rt::c_void, {
                let object_3 = buffer.arrow() as *const TestingAssemblerBuffer;
                TestingAssemblerBuffer::size(object_3)
            } as usize, PageAllocatorPermission::ReadWrite), c"SetPermissions(GetPlatformPageAllocator(), buffer->start(), buffer->size(), v8::PageAllocator::kReadWrite)");
            flood_with_nop(isolate, buffer.get());
            check!(set_permissions_void(get_platform_page_allocator(), {
                let object_3 = buffer.arrow() as *const TestingAssemblerBuffer;
                TestingAssemblerBuffer::start(object_3)
            } as *mut rt::c_void, {
                let object_3 = buffer.arrow() as *const TestingAssemblerBuffer;
                TestingAssemblerBuffer::size(object_3)
            } as usize, PageAllocatorPermission::ReadExecute), c"SetPermissions(GetPlatformPageAllocator(), buffer->start(), buffer->size(), v8::PageAllocator::kReadExecute)");
            let object_3 = buffer.arrow() as *const TestingAssemblerBuffer;
            flush_instruction_cache_void(TestingAssemblerBuffer::start(object_3) as *mut rt::c_void, {
                let object_4 = buffer.arrow() as *const TestingAssemblerBuffer;
                TestingAssemblerBuffer::size(object_4)
            }
                as usize);
            // Call into generated code.
            let _cmp = cmp_eq_impl_i32(23, GeneratedCodeI32I32_2::call(&raw mut f, 23));
            rt::check!(_cmp, v8_fatal, c"23 == f.Call(23)");
        }
    }
}

pub static I_CACHE_TEST_TEST_FLUSH_I_CACHE_OF_EXECUTABLE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_i_cache_test_test_flush_i_cache_of_executable_test_test_info() {
    *I_CACHE_TEST_TEST_FLUSH_I_CACHE_OF_EXECUTABLE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrICacheTestTestFlushICacheOfExecutableTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ICacheTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TestFlushICacheOfExecutable".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/codegen/icache-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    148,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/codegen/icache-unittest.cc".as_ptr(),
                148,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/codegen/icache-unittest.cc".as_ptr(),
                148,
            ),
            UniquePtrICacheTestTestFlushICacheOfExecutableTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ICacheTestTestFlushICacheOfExecutableTest>>(TestFactoryImplVtable::<ICacheTestTestFlushICacheOfExecutableTest>::new_i_cache_test_test_flush_i_cache_of_executable_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ICacheTestTestFlushICacheOfExecutableTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const I_CACHE_TEST_TEST_FLUSH_I_CACHE_OF_EXECUTABLE_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Note that this order of operations is not supported on ARM32/64 because on
        // some older ARM32/64 kernels there is a bug which causes an access error on
        // cache flush instructions to trigger access error on non-writable memory.
        // See https://bugs.chromium.org/p/v8/issues/detail?id=8157
        //
        // Also note that this requires {kBufferSize == 8 * KB} to reproduce.
        //
        // The order of operations in V8 is akin to {TestFlushICacheOfWritable} above.
        // It is hence OK to disable the below test on some architectures. Only the
        // above test case should remain enabled on all architectures.

        // Order of operation for this test case:
        //   exec -> perm(RW) -> patch -> perm(RX) -> flush -> exec
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ICacheTestTestFlushICacheOfExecutableTestVtable {
    pub destroy: unsafe fn(*mut ICacheTestTestFlushICacheOfExecutableTest),
    pub delete: unsafe fn(*mut ICacheTestTestFlushICacheOfExecutableTest),
    pub set_up: unsafe fn(*mut ICacheTestTestFlushICacheOfExecutableTest),
    pub tear_down: unsafe fn(*mut ICacheTestTestFlushICacheOfExecutableTest),
    pub test_body: unsafe fn(*mut ICacheTestTestFlushICacheOfExecutableTest),
    pub setup: unsafe fn(*mut ICacheTestTestFlushICacheOfExecutableTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static I_CACHE_TEST_TEST_FLUSH_I_CACHE_OF_EXECUTABLE_TEST_VTABLE: rt::Const<(
    rt::VTable<ICacheTestTestFlushICacheOfExecutableTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ICacheTestTestFlushICacheOfExecutableTestVtable {
        destroy: ICacheTestTestFlushICacheOfExecutableTest::destroy,
        delete: |p0| unsafe {
            ICacheTestTestFlushICacheOfExecutableTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ICacheTestTestFlushICacheOfExecutableTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Order of operation for this test case:
///   perm(RWX) -> exec -> patch -> flush -> exec
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ICacheTestTestFlushICacheOfWritableAndExecutableTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl ICacheTestTestFlushICacheOfWritableAndExecutableTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let _handles = rt::scoped(HandleScope::new(isolate));
        for _ in 0..NUM_ITERATIONS {
            rt::scoped!(
                UniquePtrTestingAssemblerBuffer,
                buffer = allocate_assembler_buffer(
                    BUFFER_SIZE as usize,
                    std::ptr::null_mut::<rt::c_void>(),
                    JitPermission::MapAsJittable
                )
            );
            // Allow calling the function from C++.
            let object = buffer.arrow() as *const TestingAssemblerBuffer;
            let mut f = GeneratedCodeI32I32_2::from_buffer(isolate, TestingAssemblerBuffer::start(object));
            TestingAssemblerBuffer::make_writable_and_executable(buffer.arrow());
            {
                rt::object!(rw_scope = RwxMemoryWriteScopeForTesting::construct());
                flood_with_inc(isolate, buffer.get());
                let object_2 = buffer.arrow() as *const TestingAssemblerBuffer;
                flush_instruction_cache_void(TestingAssemblerBuffer::start(object_2) as *mut rt::c_void, {
                    let object_3 = buffer.arrow() as *const TestingAssemblerBuffer;
                    TestingAssemblerBuffer::size(object_3)
                }
                    as usize);
            }
            // Call into generated code.
            let _cmp = cmp_eq_impl_i32(23 + NUM_INSTR, GeneratedCodeI32I32_2::call(&raw mut f, 23));
            rt::check!(_cmp, v8_fatal, c"23 + kNumInstr == f.Call(23)");
            {
                rt::object!(rw_scope = RwxMemoryWriteScopeForTesting::construct());
                flood_with_nop(isolate, buffer.get());
                let object_2 = buffer.arrow() as *const TestingAssemblerBuffer;
                flush_instruction_cache_void(TestingAssemblerBuffer::start(object_2) as *mut rt::c_void, {
                    let object_3 = buffer.arrow() as *const TestingAssemblerBuffer;
                    TestingAssemblerBuffer::size(object_3)
                }
                    as usize);
            }
            // Call into generated code.
            let _cmp = cmp_eq_impl_i32(23, GeneratedCodeI32I32_2::call(&raw mut f, 23));
            rt::check!(_cmp, v8_fatal, c"23 == f.Call(23)");
        }
    }
}

pub static I_CACHE_TEST_TEST_FLUSH_I_CACHE_OF_WRITABLE_AND_EXECUTABLE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_i_cache_test_test_flush_i_cache_of_writable_and_executable_test_test_info() {
    *I_CACHE_TEST_TEST_FLUSH_I_CACHE_OF_WRITABLE_AND_EXECUTABLE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrICacheTestTestFlushICacheOfWritableAndExecutableTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ICacheTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TestFlushICacheOfWritableAndExecutable".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/codegen/icache-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    180,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/codegen/icache-unittest.cc".as_ptr(),
                180,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/codegen/icache-unittest.cc".as_ptr(),
                180,
            ),
            UniquePtrICacheTestTestFlushICacheOfWritableAndExecutableTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ICacheTestTestFlushICacheOfWritableAndExecutableTest>>(TestFactoryImplVtable::<ICacheTestTestFlushICacheOfWritableAndExecutableTest>::new_i_cache_test_test_flush_i_cache_of_writable_and_executable_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ICacheTestTestFlushICacheOfWritableAndExecutableTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const I_CACHE_TEST_TEST_FLUSH_I_CACHE_OF_WRITABLE_AND_EXECUTABLE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // Order of operation for this test case:
        //   perm(RWX) -> exec -> patch -> flush -> exec
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ICacheTestTestFlushICacheOfWritableAndExecutableTestVtable {
    pub destroy: unsafe fn(*mut ICacheTestTestFlushICacheOfWritableAndExecutableTest),
    pub delete: unsafe fn(*mut ICacheTestTestFlushICacheOfWritableAndExecutableTest),
    pub set_up: unsafe fn(*mut ICacheTestTestFlushICacheOfWritableAndExecutableTest),
    pub tear_down: unsafe fn(*mut ICacheTestTestFlushICacheOfWritableAndExecutableTest),
    pub test_body: unsafe fn(*mut ICacheTestTestFlushICacheOfWritableAndExecutableTest),
    pub setup:
        unsafe fn(*mut ICacheTestTestFlushICacheOfWritableAndExecutableTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static I_CACHE_TEST_TEST_FLUSH_I_CACHE_OF_WRITABLE_AND_EXECUTABLE_TEST_VTABLE: rt::Const<(
    rt::VTable<ICacheTestTestFlushICacheOfWritableAndExecutableTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ICacheTestTestFlushICacheOfWritableAndExecutableTestVtable {
        destroy: ICacheTestTestFlushICacheOfWritableAndExecutableTest::destroy,
        delete: |p0| unsafe {
            ICacheTestTestFlushICacheOfWritableAndExecutableTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ICacheTestTestFlushICacheOfWritableAndExecutableTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
