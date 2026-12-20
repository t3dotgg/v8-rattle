// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/codegen/icache-unittest.cc

use crate::include::v8_internal::KB;
use crate::include::v8_platform::PageAllocator;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{__Cr_unique_ptr_8ec1_f8ec1, make_unique_T_712, unique_ptr_45bf, unique_ptr_7c18};
use crate::lib::string::string;
use crate::opaque::CodeObjectRequiredTag;
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_52daf};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::codegen::code_desc::CodeDesc;
use crate::src::codegen::flush_instruction_cache::FlushInstructionCache_void_ptr;
use crate::src::codegen::x64::assembler_x64::{Assembler, Immediate};
use crate::src::codegen::x64::macro_assembler_x64::MacroAssembler;
use crate::src::codegen::x64::register_x64::{kCArgRegs, rax};
use crate::src::common::code_memory_access::RwxMemoryWriteScopeForTesting;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::simulator::GeneratedCode_i32_i32;
use crate::src::handles::handles::HandleScope;
use crate::src::utils::allocation::{GetPlatformPageAllocator, SetPermissions_void_ptr, jit_permission};
use crate::test_::common::assembler_tester::{AllocateAssemblerBuffer, AssemblerBufferWriteScope, TestingAssemblerBuffer};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::internal_GetTypeId_TestWithIsolate_417_06a64;
use crate::test_::unittests::test_utils::{
    WithInternalIsolateMixin, WithIsolateMixin_TestWithPlatform, WithIsolateScopeMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver_TestWithIsolate, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

pub const kNumInstr: i32 = 100;

pub const kNumIterations: i32 = 5;

pub const kBufferSize: i32 = 8 * KB;

pub unsafe fn FloodWithInc(isolate: *mut Isolate, buffer: *mut TestingAssemblerBuffer) {
    rt::local!(masm, MacroAssembler);
    MacroAssembler::ctor(
        masm,
        isolate,
        StrongAlias::<CodeObjectRequiredTag, bool>::base_new_T_68e01(true),
        TestingAssemblerBuffer::CreateView(buffer),
    );
    let _masm = rt::guard(masm);
    Assembler::movl_Register_Register(masm as *mut Assembler, rax, (*kCArgRegs.p())[0]);
    for _ in 0..kNumInstr {
        Assembler::addl_Register_Immediate(masm as *mut Assembler, rax, Immediate::new(1));
    }
    MacroAssembler::Ret(masm);
    let mut desc = CodeDesc::new();
    Assembler::GetCode(masm as *mut Assembler, isolate, &raw mut desc);
}

pub unsafe fn FloodWithNop(isolate: *mut Isolate, buffer: *mut TestingAssemblerBuffer) {
    rt::local!(masm, MacroAssembler);
    MacroAssembler::ctor(
        masm,
        isolate,
        StrongAlias::<CodeObjectRequiredTag, bool>::base_new_T_68e01(true),
        TestingAssemblerBuffer::CreateView(buffer),
    );
    let _masm = rt::guard(masm);
    Assembler::movl_Register_Register(masm as *mut Assembler, rax, (*kCArgRegs.p())[0]);
    for _ in 0..kNumInstr {
        Assembler::nop(masm as *mut Assembler);
    }
    MacroAssembler::Ret(masm);
    let mut desc = CodeDesc::new();
    Assembler::GetCode(masm as *mut Assembler, isolate, &raw mut desc);
}

/// Order of operation for this test case:
///   exec -> perm(RW) -> patch -> flush -> perm(RX) -> exec
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ICacheTest_TestFlushICacheOfWritable_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ICacheTest_TestFlushICacheOfWritable_Test_vtable {
    pub destroy: unsafe fn(*mut ICacheTest_TestFlushICacheOfWritable_Test),
    pub delete: unsafe fn(*mut ICacheTest_TestFlushICacheOfWritable_Test),
    pub SetUp: unsafe fn(*mut ICacheTest_TestFlushICacheOfWritable_Test),
    pub TearDown: unsafe fn(*mut ICacheTest_TestFlushICacheOfWritable_Test),
    pub TestBody: unsafe fn(*mut ICacheTest_TestFlushICacheOfWritable_Test),
    pub Setup: unsafe fn(*mut ICacheTest_TestFlushICacheOfWritable_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ICacheTest_TestFlushICacheOfWritable_Test_VTABLE: rt::Const<(
    rt::VTable<ICacheTest_TestFlushICacheOfWritable_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ICacheTest_TestFlushICacheOfWritable_Test_vtable {
        destroy: ICacheTest_TestFlushICacheOfWritable_Test::dtor,
        delete: |p0| unsafe {
            ICacheTest_TestFlushICacheOfWritable_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ICacheTest_TestFlushICacheOfWritable_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ICacheTest_TestFlushICacheOfWritable_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ICacheTest_TestFlushICacheOfWritable_Test_VTABLE.0.0.slots as *const rt::Table;
        // Order of operation for this test case:
        //   exec -> perm(RW) -> patch -> flush -> perm(RX) -> exec
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let _handles = rt::scoped(HandleScope::new(isolate));
        for _ in 0..kNumIterations {
            let mut buffer = AllocateAssemblerBuffer(
                kBufferSize as usize,
                std::ptr::null_mut::<rt::c_void>(),
                jit_permission::kMapAsJittable,
            );
            let _buffer = rt::guard(&raw mut buffer);
            // Allow calling the function from C++.
            let this_1 = buffer.op_arrow() as *const TestingAssemblerBuffer;
            let mut f = GeneratedCode_i32_i32::internal_FromBuffer_Isolate_ptr_u8_ptr_63487(
                isolate,
                TestingAssemblerBuffer::start(this_1),
            );
            {
                rt::local!(rw_buffer_scope, AssemblerBufferWriteScope);
                AssemblerBufferWriteScope::ctor(rw_buffer_scope, buffer.op_deref());
                let _rw_buffer_scope = rt::guard(rw_buffer_scope);
                FloodWithInc(isolate, buffer.get());
                let this_2 = buffer.op_arrow() as *const TestingAssemblerBuffer;
                FlushInstructionCache_void_ptr(TestingAssemblerBuffer::start(this_2) as *mut rt::c_void, {
                    let this_3 = buffer.op_arrow() as *const TestingAssemblerBuffer;
                    TestingAssemblerBuffer::size(this_3)
                }
                    as usize);
            }
            // Call into generated code.
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                23 + kNumInstr,
                GeneratedCode_i32_i32::internal_Call_i32_dfc49(&raw mut f, 23),
            );
            rt::check!(_cmp, V8_Fatal, c"23 + kNumInstr == f.Call(23)");
            {
                rt::local!(rw_buffer_scope, AssemblerBufferWriteScope);
                AssemblerBufferWriteScope::ctor(rw_buffer_scope, buffer.op_deref());
                let _rw_buffer_scope_2 = rt::guard(rw_buffer_scope);
                FloodWithNop(isolate, buffer.get());
                let this_4 = buffer.op_arrow() as *const TestingAssemblerBuffer;
                FlushInstructionCache_void_ptr(TestingAssemblerBuffer::start(this_4) as *mut rt::c_void, {
                    let this_5 = buffer.op_arrow() as *const TestingAssemblerBuffer;
                    TestingAssemblerBuffer::size(this_5)
                }
                    as usize);
            }
            // Call into generated code.
            let _cmp = base_CmpEQImpl_T_T_424_52daf(23, GeneratedCode_i32_i32::internal_Call_i32_dfc49(&raw mut f, 23));
            rt::check!(_cmp, V8_Fatal, c"23 == f.Call(23)");
        }
    }
}

pub static ICacheTest_TestFlushICacheOfWritable_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ICacheTest_TestFlushICacheOfWritable_Test_test_info_() {
    *ICacheTest_TestFlushICacheOfWritable_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_7c18);
            string::ctor_0(t_1.p(), c"ICacheTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"TestFlushICacheOfWritable".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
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
                internal_GetTypeId_TestWithIsolate_417_06a64(),
                SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/codegen/icache-unittest.cc".as_ptr(),
                    104,
                ),
                SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/codegen/icache-unittest.cc".as_ptr(),
                    104,
                ),
                unique_ptr_7c18::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<ICacheTest_TestFlushICacheOfWritable_Test>>(
                        TestFactoryImpl::<ICacheTest_TestFlushICacheOfWritable_Test>::internal_new_29447(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl ICacheTest_TestFlushICacheOfWritable_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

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
pub struct ICacheTest_TestFlushICacheOfExecutable_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ICacheTest_TestFlushICacheOfExecutable_Test_vtable {
    pub destroy: unsafe fn(*mut ICacheTest_TestFlushICacheOfExecutable_Test),
    pub delete: unsafe fn(*mut ICacheTest_TestFlushICacheOfExecutable_Test),
    pub SetUp: unsafe fn(*mut ICacheTest_TestFlushICacheOfExecutable_Test),
    pub TearDown: unsafe fn(*mut ICacheTest_TestFlushICacheOfExecutable_Test),
    pub TestBody: unsafe fn(*mut ICacheTest_TestFlushICacheOfExecutable_Test),
    pub Setup: unsafe fn(*mut ICacheTest_TestFlushICacheOfExecutable_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ICacheTest_TestFlushICacheOfExecutable_Test_VTABLE: rt::Const<(
    rt::VTable<ICacheTest_TestFlushICacheOfExecutable_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ICacheTest_TestFlushICacheOfExecutable_Test_vtable {
        destroy: ICacheTest_TestFlushICacheOfExecutable_Test::dtor,
        delete: |p0| unsafe {
            ICacheTest_TestFlushICacheOfExecutable_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ICacheTest_TestFlushICacheOfExecutable_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ICacheTest_TestFlushICacheOfExecutable_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ICacheTest_TestFlushICacheOfExecutable_Test_VTABLE.0.0.slots as *const rt::Table;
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

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let _handles = rt::scoped(HandleScope::new(isolate));
        for _ in 0..kNumIterations {
            let mut buffer = AllocateAssemblerBuffer(
                kBufferSize as usize,
                std::ptr::null_mut::<rt::c_void>(),
                jit_permission::kMapAsJittable,
            );
            let _buffer = rt::guard(&raw mut buffer);
            // Allow calling the function from C++.
            let this_1 = buffer.op_arrow() as *const TestingAssemblerBuffer;
            let mut f = GeneratedCode_i32_i32::internal_FromBuffer_Isolate_ptr_u8_ptr_63487(
                isolate,
                TestingAssemblerBuffer::start(this_1),
            );
            rt::check!(SetPermissions_void_ptr(GetPlatformPageAllocator(), {
                let this_2 = buffer.op_arrow() as *const TestingAssemblerBuffer;
                TestingAssemblerBuffer::start(this_2)
            } as *mut rt::c_void, {
                let this_3 = buffer.op_arrow() as *const TestingAssemblerBuffer;
                TestingAssemblerBuffer::size(this_3)
            } as usize, PageAllocator::kReadWrite), V8_Fatal, c"SetPermissions(GetPlatformPageAllocator(), buffer->start(), buffer->size(), v8::PageAllocator::kReadWrite)");
            FloodWithInc(isolate, buffer.get());
            rt::check!(SetPermissions_void_ptr(GetPlatformPageAllocator(), {
                let this_4 = buffer.op_arrow() as *const TestingAssemblerBuffer;
                TestingAssemblerBuffer::start(this_4)
            } as *mut rt::c_void, {
                let this_5 = buffer.op_arrow() as *const TestingAssemblerBuffer;
                TestingAssemblerBuffer::size(this_5)
            } as usize, PageAllocator::kReadExecute), V8_Fatal, c"SetPermissions(GetPlatformPageAllocator(), buffer->start(), buffer->size(), v8::PageAllocator::kReadExecute)");
            let this_6 = buffer.op_arrow() as *const TestingAssemblerBuffer;
            FlushInstructionCache_void_ptr(TestingAssemblerBuffer::start(this_6) as *mut rt::c_void, {
                let this_7 = buffer.op_arrow() as *const TestingAssemblerBuffer;
                TestingAssemblerBuffer::size(this_7)
            }
                as usize);
            // Call into generated code.
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                23 + kNumInstr,
                GeneratedCode_i32_i32::internal_Call_i32_dfc49(&raw mut f, 23),
            );
            rt::check!(_cmp, V8_Fatal, c"23 + kNumInstr == f.Call(23)");
            rt::check!(SetPermissions_void_ptr(GetPlatformPageAllocator(), {
                let this_8 = buffer.op_arrow() as *const TestingAssemblerBuffer;
                TestingAssemblerBuffer::start(this_8)
            } as *mut rt::c_void, {
                let this_9 = buffer.op_arrow() as *const TestingAssemblerBuffer;
                TestingAssemblerBuffer::size(this_9)
            } as usize, PageAllocator::kReadWrite), V8_Fatal, c"SetPermissions(GetPlatformPageAllocator(), buffer->start(), buffer->size(), v8::PageAllocator::kReadWrite)");
            FloodWithNop(isolate, buffer.get());
            rt::check!(SetPermissions_void_ptr(GetPlatformPageAllocator(), {
                let this_10 = buffer.op_arrow() as *const TestingAssemblerBuffer;
                TestingAssemblerBuffer::start(this_10)
            } as *mut rt::c_void, {
                let this_11 = buffer.op_arrow() as *const TestingAssemblerBuffer;
                TestingAssemblerBuffer::size(this_11)
            } as usize, PageAllocator::kReadExecute), V8_Fatal, c"SetPermissions(GetPlatformPageAllocator(), buffer->start(), buffer->size(), v8::PageAllocator::kReadExecute)");
            let this_12 = buffer.op_arrow() as *const TestingAssemblerBuffer;
            FlushInstructionCache_void_ptr(TestingAssemblerBuffer::start(this_12) as *mut rt::c_void, {
                let this_13 = buffer.op_arrow() as *const TestingAssemblerBuffer;
                TestingAssemblerBuffer::size(this_13)
            }
                as usize);
            // Call into generated code.
            let _cmp = base_CmpEQImpl_T_T_424_52daf(23, GeneratedCode_i32_i32::internal_Call_i32_dfc49(&raw mut f, 23));
            rt::check!(_cmp, V8_Fatal, c"23 == f.Call(23)");
        }
    }
}

pub static ICacheTest_TestFlushICacheOfExecutable_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ICacheTest_TestFlushICacheOfExecutable_Test_test_info_() {
    *ICacheTest_TestFlushICacheOfExecutable_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_45bf);
        string::ctor_0(t_1.p(), c"ICacheTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TestFlushICacheOfExecutable".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/codegen/icache-unittest.cc".as_ptr(),
                148,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/codegen/icache-unittest.cc".as_ptr(),
                148,
            ),
            unique_ptr_45bf::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ICacheTest_TestFlushICacheOfExecutable_Test>>(
                    TestFactoryImpl::<ICacheTest_TestFlushICacheOfExecutable_Test>::internal_new_37591(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ICacheTest_TestFlushICacheOfExecutable_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

/// Order of operation for this test case:
///   perm(RWX) -> exec -> patch -> flush -> exec
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ICacheTest_TestFlushICacheOfWritableAndExecutable_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ICacheTest_TestFlushICacheOfWritableAndExecutable_Test_vtable {
    pub destroy: unsafe fn(*mut ICacheTest_TestFlushICacheOfWritableAndExecutable_Test),
    pub delete: unsafe fn(*mut ICacheTest_TestFlushICacheOfWritableAndExecutable_Test),
    pub SetUp: unsafe fn(*mut ICacheTest_TestFlushICacheOfWritableAndExecutable_Test),
    pub TearDown: unsafe fn(*mut ICacheTest_TestFlushICacheOfWritableAndExecutable_Test),
    pub TestBody: unsafe fn(*mut ICacheTest_TestFlushICacheOfWritableAndExecutable_Test),
    pub Setup: unsafe fn(
        *mut ICacheTest_TestFlushICacheOfWritableAndExecutable_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ICacheTest_TestFlushICacheOfWritableAndExecutable_Test_VTABLE: rt::Const<(
    rt::VTable<ICacheTest_TestFlushICacheOfWritableAndExecutable_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ICacheTest_TestFlushICacheOfWritableAndExecutable_Test_vtable {
        destroy: ICacheTest_TestFlushICacheOfWritableAndExecutable_Test::dtor,
        delete: |p0| unsafe {
            ICacheTest_TestFlushICacheOfWritableAndExecutable_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ICacheTest_TestFlushICacheOfWritableAndExecutable_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ICacheTest_TestFlushICacheOfWritableAndExecutable_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ICacheTest_TestFlushICacheOfWritableAndExecutable_Test_VTABLE.0.0.slots as *const rt::Table;
        // Order of operation for this test case:
        //   perm(RWX) -> exec -> patch -> flush -> exec
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let _handles = rt::scoped(HandleScope::new(isolate));
        for _ in 0..kNumIterations {
            let mut buffer = AllocateAssemblerBuffer(
                kBufferSize as usize,
                std::ptr::null_mut::<rt::c_void>(),
                jit_permission::kMapAsJittable,
            );
            let _buffer = rt::guard(&raw mut buffer);
            // Allow calling the function from C++.
            let this_1 = buffer.op_arrow() as *const TestingAssemblerBuffer;
            let mut f = GeneratedCode_i32_i32::internal_FromBuffer_Isolate_ptr_u8_ptr_63487(
                isolate,
                TestingAssemblerBuffer::start(this_1),
            );
            TestingAssemblerBuffer::MakeWritableAndExecutable(buffer.op_arrow());
            {
                rt::local!(rw_scope, RwxMemoryWriteScopeForTesting);
                RwxMemoryWriteScopeForTesting::ctor(rw_scope);
                let _rw_scope = rt::guard(rw_scope);
                FloodWithInc(isolate, buffer.get());
                let this_2 = buffer.op_arrow() as *const TestingAssemblerBuffer;
                FlushInstructionCache_void_ptr(TestingAssemblerBuffer::start(this_2) as *mut rt::c_void, {
                    let this_3 = buffer.op_arrow() as *const TestingAssemblerBuffer;
                    TestingAssemblerBuffer::size(this_3)
                }
                    as usize);
            }
            // Call into generated code.
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                23 + kNumInstr,
                GeneratedCode_i32_i32::internal_Call_i32_dfc49(&raw mut f, 23),
            );
            rt::check!(_cmp, V8_Fatal, c"23 + kNumInstr == f.Call(23)");
            {
                rt::local!(rw_scope, RwxMemoryWriteScopeForTesting);
                RwxMemoryWriteScopeForTesting::ctor(rw_scope);
                let _rw_scope_2 = rt::guard(rw_scope);
                FloodWithNop(isolate, buffer.get());
                let this_4 = buffer.op_arrow() as *const TestingAssemblerBuffer;
                FlushInstructionCache_void_ptr(TestingAssemblerBuffer::start(this_4) as *mut rt::c_void, {
                    let this_5 = buffer.op_arrow() as *const TestingAssemblerBuffer;
                    TestingAssemblerBuffer::size(this_5)
                }
                    as usize);
            }
            // Call into generated code.
            let _cmp = base_CmpEQImpl_T_T_424_52daf(23, GeneratedCode_i32_i32::internal_Call_i32_dfc49(&raw mut f, 23));
            rt::check!(_cmp, V8_Fatal, c"23 == f.Call(23)");
        }
    }
}

pub static ICacheTest_TestFlushICacheOfWritableAndExecutable_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ICacheTest_TestFlushICacheOfWritableAndExecutable_Test_test_info_() {
    *ICacheTest_TestFlushICacheOfWritableAndExecutable_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_8ec1_f8ec1);
        string::ctor_0(t_1.p(), c"ICacheTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TestFlushICacheOfWritableAndExecutable".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/codegen/icache-unittest.cc".as_ptr(),
                180,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/codegen/icache-unittest.cc".as_ptr(),
                180,
            ),
            __Cr_unique_ptr_8ec1_f8ec1::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ICacheTest_TestFlushICacheOfWritableAndExecutable_Test>>(
                    TestFactoryImpl::<ICacheTest_TestFlushICacheOfWritableAndExecutable_Test>::internal_new_923b3(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ICacheTest_TestFlushICacheOfWritableAndExecutable_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}
