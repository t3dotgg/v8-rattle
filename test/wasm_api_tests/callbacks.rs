// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/wasm-api-tests/callbacks.cc

use crate::include::v8_callbacks::kNoGCCallbackFlags;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_1cb9_41cb9, __Cr_unique_ptr_3dab3, __Cr_unique_ptr_a298_0a298, make_unique_T_712, unique_ptr_293f,
    unique_ptr_6d09, unique_ptr_8afd, unique_ptr_ec05,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::base::flags::Flags;
use crate::src::codegen::signature::Signature;
use crate::src::common::globals::garbage_collection_reason;
use crate::src::execution::isolate::Isolate;
use crate::src::heap::heap::{Heap, gc_flag};
use crate::src::heap::heap_allocator::HeapAllocator;
use crate::src::wasm::c_api::StoreImpl;
use crate::src::wasm::value_type::{ValueType, kWasmExternRef, kWasmF32, kWasmF64, kWasmFuncRef, kWasmI32, kWasmI64};
use crate::src::wasm::wasm_constants::{kFuncRefCode, kVoidCode};
use crate::src::wasm::wasm_init_expr::WasmInitExpr;
use crate::src::wasm::wasm_module_builder::{WasmModuleBuilder, wasm_module_builder_import_encoding};
use crate::src::wasm::wasm_opcodes::{
    kExprCallFunction, kExprDrop, kExprEnd, kExprI32Add, kExprI32Const, kExprI32Eq, kExprI32Sub, kExprIf,
    kExprLocalGet, kExprLocalSet, kExprRefFunc, kExprRefNull, kExprReturn, kExprUnreachable,
};
use crate::test_::common::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_WasmCapiCallbacksTest, GetTypeId_WasmCapiTest,
};
use crate::test_::common::wasm::wasm_macro_gen::ToByte_ValueTypeCode;
use crate::test_::wasm_api_tests::wasm_api_test::WasmCapiTest;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
    internal_CmpHelperNE_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1477_87b83,
    internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_080c5,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};
use crate::third_party::wasm_api::wasm::{
    Extern, Foreign, Func, FuncType, Global, GlobalType, Ref, Trap, Val, ValType, destroyer, mutability, val_kind, vec,
    vec_unique_ptr_ValType_destroyer,
};

pub unsafe fn Stage2(
    env: *mut rt::c_void,
    args: *const vec<Val>,
    results: *mut vec<Val>,
) -> __Cr_unique_ptr_3dab3<Trap, destroyer> {
    rt::printf(c"Stage2...\n".as_ptr(), rt::va!());
    let self_ = env as *mut WasmCapiTest;
    let stage3 = WasmCapiTest::GetExportedFunction(self_, 1);
    let mut trap = Func::call(stage3, args, results);
    let _trap = rt::guard(&raw mut trap);
    if trap.to_bool() {
        {
            rt::temp!(t_1, vec<i8>);
            rt::printf(
                c"Stage2: got exception: %s\n".as_ptr(),
                rt::va!(vec::<i8>::get({
                    Trap::message(t_1.p(), trap.op_arrow());
                    t_1.live()
                })),
            );
        }
    } else {
        rt::printf(c"Stage2: call successful\n".as_ptr(), rt::va!());
    }
    core::mem::forget(_trap);
    trap
}

pub unsafe fn Stage4_GC(
    env: *mut rt::c_void,
    args: *const vec<Val>,
    results: *mut vec<Val>,
) -> __Cr_unique_ptr_3dab3<Trap, destroyer> {
    rt::printf(c"Stage4...\n".as_ptr(), rt::va!());
    let isolate = env as *mut Isolate;
    Heap::PreciseCollectAllGarbage(
        Isolate::heap(isolate),
        <Flags<u8>>::base_new_T_a7beb(gc_flag::kForced),
        garbage_collection_reason::kTesting,
        kNoGCCallbackFlags,
    );
    {
        rt::temp!(t_1, Val);
        Val::i32_(t_1.p(), Val::i32__const(vec::<Val>::wasm_op_index_usize_const_964e9(args, 0)).wrapping_add(1));
        let a_2 = t_1.live();
        Val::op_assign(vec::<Val>::wasm_op_index_usize_9cb95(results, 0), a_2);
    }
    __Cr_unique_ptr_3dab3::<Trap, destroyer>::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiCallbacksTest {
    pub base: WasmCapiTest,
    pub stage2_: __Cr_unique_ptr_3dab3<Func, destroyer>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiCallbacksTest_vtable {
    pub destroy: unsafe fn(*mut WasmCapiCallbacksTest),
    pub delete: unsafe fn(*mut WasmCapiCallbacksTest),
    pub SetUp: unsafe fn(*mut WasmCapiCallbacksTest),
    pub TearDown: unsafe fn(*mut WasmCapiCallbacksTest),
    pub TestBody: unsafe fn(*mut WasmCapiCallbacksTest),
    pub Setup: unsafe fn(*mut WasmCapiCallbacksTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmCapiCallbacksTest_VTABLE: rt::Const<(rt::VTable<WasmCapiCallbacksTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmCapiCallbacksTest_vtable {
            destroy: WasmCapiCallbacksTest::dtor,
            delete: |p0| unsafe {
                WasmCapiCallbacksTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WasmCapiCallbacksTest {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const WasmCapiCallbacksTest_VTABLE.0.0.slots as *const rt::Table;
        __Cr_unique_ptr_3dab3::<Func, destroyer>::__Cr_dtor_5cd0d(&raw mut (*this).stage2_);
        WasmCapiTest::dtor(this as *mut WasmCapiTest);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmCapiTest::ctor(this as *mut WasmCapiTest);
        (*this).base.base.vptr = &raw const WasmCapiCallbacksTest_VTABLE.0.0.slots as *const rt::Table;
        (*this).stage2_ = __Cr_unique_ptr_3dab3::<Func, destroyer>::new_157();
        // Build the following function:
        // int32 stage1(int32 arg0) { return stage2(arg0); }
        let stage2_index = WasmModuleBuilder::AddImport_FunctionSig_ptr(
            WasmCapiTest::builder(this as *mut WasmCapiTest),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"stage2".as_ptr(),
                __size_: 6,
                _of: std::marker::PhantomData,
            },
            WasmCapiTest::wasm_i_i_sig(this as *mut WasmCapiTest),
            basic_string_view::<i8, char_traits_i8>::new(),
            false,
            wasm_module_builder_import_encoding::kRegular,
        );
        let mut code: [u8; 4] = [kExprLocalGet as u8, 0, kExprCallFunction as u8, stage2_index as u8];
        Self::AddExportedFunction(
            this,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"stage1".as_ptr(),
                __size_: 6,
                _of: std::marker::PhantomData,
            },
            &raw mut code as *mut u8,
            size_of::<[u8; 4]>(),
        );
        __Cr_unique_ptr_3dab3::<Func, destroyer>::op_assign_unique_ptr_Func_destroyer_ref(
            &raw mut (*this).stage2_,
            &mut rt::scoped(Func::make_void_ptr(
                WasmCapiTest::store(this as *mut WasmCapiTest),
                WasmCapiTest::cpp_i_i_sig(this as *mut WasmCapiTest),
                Some(Stage2),
                this as *mut rt::c_void,
                None,
            ))
            .0,
        );
    }

    #[inline]
    pub unsafe fn stage2(this: *mut Self) -> *mut Func { (*this).stage2_.get() }

    #[inline]
    pub unsafe fn AddExportedFunction(
        this: *mut Self,
        name: basic_string_view<i8, char_traits_i8>,
        code: *mut u8,
        code_size: usize,
    ) {
        WasmCapiTest::AddExportedFunction(
            this as *mut WasmCapiTest,
            name,
            code,
            code_size,
            WasmCapiTest::wasm_i_i_sig(this as *mut WasmCapiTest),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiCallbacksTest_Trap_Test {
    pub base: WasmCapiCallbacksTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiCallbacksTest_Trap_Test_vtable {
    pub destroy: unsafe fn(*mut WasmCapiCallbacksTest_Trap_Test),
    pub delete: unsafe fn(*mut WasmCapiCallbacksTest_Trap_Test),
    pub SetUp: unsafe fn(*mut WasmCapiCallbacksTest_Trap_Test),
    pub TearDown: unsafe fn(*mut WasmCapiCallbacksTest_Trap_Test),
    pub TestBody: unsafe fn(*mut WasmCapiCallbacksTest_Trap_Test),
    pub Setup: unsafe fn(*mut WasmCapiCallbacksTest_Trap_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmCapiCallbacksTest_Trap_Test_VTABLE: rt::Const<(rt::VTable<WasmCapiCallbacksTest_Trap_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmCapiCallbacksTest_Trap_Test_vtable {
            destroy: WasmCapiCallbacksTest_Trap_Test::dtor,
            delete: |p0| unsafe {
                WasmCapiCallbacksTest_Trap_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: WasmCapiCallbacksTest_Trap_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WasmCapiCallbacksTest_Trap_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        // Build the following function:
        // int32 stage3_trap(int32 arg0) { unreachable(); }
        let mut code: [u8; 1] = [kExprUnreachable as u8];
        WasmCapiCallbacksTest::AddExportedFunction(
            this as *mut WasmCapiCallbacksTest,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"stage3_trap".as_ptr(),
                __size_: 11,
                _of: std::marker::PhantomData,
            },
            &raw mut code as *mut u8,
            size_of::<[u8; 1]>(),
        );
        let mut imports = rt::room!(vec<*mut Extern>);
        vec::<*mut Extern>::make_Func_ptr(
            &raw mut imports,
            WasmCapiCallbacksTest::stage2(this as *mut WasmCapiCallbacksTest),
        );
        let _imports = rt::guard(&raw mut imports);
        WasmCapiTest::Instantiate(this as *mut WasmCapiTest, &raw mut imports);
        let mut args = rt::room!(vec<Val>);
        {
            rt::temp!(t_1, Val);
            Val::i32_(t_1.p(), 42);
            vec::<Val>::make_Val(&raw mut args, t_1.live());
        }
        let _args = rt::guard(&raw mut args);
        let mut results = rt::room!(vec<Val>);
        vec::<Val>::wasm_make_uninitialized_usize_b94ff(&raw mut results, 1);
        let _results = rt::guard(&raw mut results);
        let mut trap = Func::call(
            WasmCapiTest::GetExportedFunction(this as *mut WasmCapiTest, 0),
            &raw const args,
            &raw mut results,
        );
        let _trap = rt::guard(&raw mut trap);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1477_87b83::<Trap>(
                &raw mut gtest_ar,
                c"trap".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const trap,
                &std::ptr::null_mut::<rt::c_void>(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        74,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
        }
        {
            rt::temp!(t_5, vec<i8>);
            rt::printf(
                c"Stage0: Got trap as expected: %s\n".as_ptr(),
                rt::va!(vec::<i8>::get({
                    Trap::message(t_5.p(), trap.op_arrow());
                    t_5.live()
                })),
            );
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmCapiCallbacksTest::ctor(this as *mut WasmCapiCallbacksTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmCapiCallbacksTest_Trap_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmCapiCallbacksTest_Trap_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmCapiCallbacksTest_Trap_Test_test_info_() {
    *WasmCapiCallbacksTest_Trap_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_293f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmCapiCallbacksTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Trap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    63,
                );
                t_2.live()
            },
            GetTypeId_WasmCapiCallbacksTest(),
            SuiteApiResolver::<WasmCapiCallbacksTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                63,
            ),
            SuiteApiResolver::<WasmCapiCallbacksTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                63,
            ),
            unique_ptr_293f::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmCapiCallbacksTest_Trap_Test>>(TestFactoryImpl::<
                    WasmCapiCallbacksTest_Trap_Test,
                >::internal_new_dc4f6(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmCapiCallbacksTest_Trap_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmCapiCallbacksTest::dtor(this as *mut WasmCapiCallbacksTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiCallbacksTest_GC_Test {
    pub base: WasmCapiCallbacksTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiCallbacksTest_GC_Test_vtable {
    pub destroy: unsafe fn(*mut WasmCapiCallbacksTest_GC_Test),
    pub delete: unsafe fn(*mut WasmCapiCallbacksTest_GC_Test),
    pub SetUp: unsafe fn(*mut WasmCapiCallbacksTest_GC_Test),
    pub TearDown: unsafe fn(*mut WasmCapiCallbacksTest_GC_Test),
    pub TestBody: unsafe fn(*mut WasmCapiCallbacksTest_GC_Test),
    pub Setup: unsafe fn(*mut WasmCapiCallbacksTest_GC_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmCapiCallbacksTest_GC_Test_VTABLE: rt::Const<(rt::VTable<WasmCapiCallbacksTest_GC_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmCapiCallbacksTest_GC_Test_vtable {
            destroy: WasmCapiCallbacksTest_GC_Test::dtor,
            delete: |p0| unsafe {
                WasmCapiCallbacksTest_GC_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: WasmCapiCallbacksTest_GC_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WasmCapiCallbacksTest_GC_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        // Build the following function:
        // int32 stage3_to4(int32 arg0) { return stage4(arg0); }
        let stage4_index = WasmModuleBuilder::AddImport_FunctionSig_ptr(
            WasmCapiTest::builder(this as *mut WasmCapiTest),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"stage4".as_ptr(),
                __size_: 6,
                _of: std::marker::PhantomData,
            },
            WasmCapiTest::wasm_i_i_sig(this as *mut WasmCapiTest),
            basic_string_view::<i8, char_traits_i8>::new(),
            false,
            wasm_module_builder_import_encoding::kRegular,
        );
        let mut code: [u8; 4] = [kExprLocalGet as u8, 0, kExprCallFunction as u8, stage4_index as u8];
        WasmCapiCallbacksTest::AddExportedFunction(
            this as *mut WasmCapiCallbacksTest,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"stage3_to4".as_ptr(),
                __size_: 10,
                _of: std::marker::PhantomData,
            },
            &raw mut code as *mut u8,
            size_of::<[u8; 4]>(),
        );
        let isolate = StoreImpl::i_isolate(WasmCapiTest::store(this as *mut WasmCapiTest) as *const StoreImpl);
        let mut stage4 = Func::make_void_ptr(
            WasmCapiTest::store(this as *mut WasmCapiTest),
            WasmCapiTest::cpp_i_i_sig(this as *mut WasmCapiTest),
            Some(Stage4_GC),
            isolate as *mut rt::c_void,
            None,
        );
        let _stage4 = rt::guard(&raw mut stage4);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"cpp_i_i_sig()->params().size()".as_ptr(),
                c"stage4->type()->params().size()".as_ptr(),
                &vec_unique_ptr_ValType_destroyer::size(FuncType::params(WasmCapiTest::cpp_i_i_sig(
                    this as *mut WasmCapiTest,
                ))),
                &vec_unique_ptr_ValType_destroyer::size(FuncType::params(
                    rt::scoped(Func::type_(stage4.op_arrow())).0.op_arrow(),
                )),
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
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        88,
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
                c"cpp_i_i_sig()->results().size()".as_ptr(),
                c"stage4->type()->results().size()".as_ptr(),
                &vec_unique_ptr_ValType_destroyer::size(FuncType::results(WasmCapiTest::cpp_i_i_sig(
                    this as *mut WasmCapiTest,
                ))),
                &vec_unique_ptr_ValType_destroyer::size(FuncType::results(
                    rt::scoped(Func::type_(stage4.op_arrow())).0.op_arrow(),
                )),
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
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        89,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        let mut imports = rt::room!(vec<*mut Extern>);
        vec::<*mut Extern>::make_T::<Func>(
            &raw mut imports,
            WasmCapiCallbacksTest::stage2(this as *mut WasmCapiCallbacksTest),
            stage4.get(),
        );
        let _imports = rt::guard(&raw mut imports);
        WasmCapiTest::Instantiate(this as *mut WasmCapiTest, &raw mut imports);
        let mut args = rt::room!(vec<Val>);
        {
            rt::temp!(t_7, Val);
            Val::i32_(t_7.p(), 42);
            vec::<Val>::make_Val(&raw mut args, t_7.live());
        }
        let _args = rt::guard(&raw mut args);
        let mut results = rt::room!(vec<Val>);
        vec::<Val>::wasm_make_uninitialized_usize_b94ff(&raw mut results, 1);
        let _results = rt::guard(&raw mut results);
        let mut trap = Func::call(
            WasmCapiTest::GetExportedFunction(this as *mut WasmCapiTest, 0),
            &raw const args,
            &raw mut results,
        );
        let _trap = rt::guard(&raw mut trap);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1415_2b251::<Trap, destroyer>(
                &raw mut gtest_ar,
                c"trap".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const trap,
                &std::ptr::null_mut::<rt::c_void>(),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        95,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"43".as_ptr(),
                c"results[0].i32()".as_ptr(),
                &43,
                &Val::i32__const(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut results, 0)),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        96,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmCapiCallbacksTest::ctor(this as *mut WasmCapiCallbacksTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmCapiCallbacksTest_GC_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmCapiCallbacksTest_GC_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmCapiCallbacksTest_GC_Test_test_info_() {
    *WasmCapiCallbacksTest_GC_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6d09);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmCapiCallbacksTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GC".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    78,
                );
                t_2.live()
            },
            GetTypeId_WasmCapiCallbacksTest(),
            SuiteApiResolver::<WasmCapiCallbacksTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                78,
            ),
            SuiteApiResolver::<WasmCapiCallbacksTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                78,
            ),
            unique_ptr_6d09::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmCapiCallbacksTest_GC_Test>>(TestFactoryImpl::<
                    WasmCapiCallbacksTest_GC_Test,
                >::internal_new_764fd(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmCapiCallbacksTest_GC_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmCapiCallbacksTest::dtor(this as *mut WasmCapiCallbacksTest); }
}

pub unsafe fn FibonacciC(
    env: *mut rt::c_void,
    args: *const vec<Val>,
    results: *mut vec<Val>,
) -> __Cr_unique_ptr_3dab3<Trap, destroyer> {
    let x = Val::i32__const(vec::<Val>::wasm_op_index_usize_const_964e9(args, 0));
    if x == 0 || x == 1 {
        {
            rt::temp!(t_1, Val);
            Val::i32_(t_1.p(), x);
            let a_2 = t_1.live();
            Val::op_assign(vec::<Val>::wasm_op_index_usize_9cb95(results, 0), a_2);
        }
        return __Cr_unique_ptr_3dab3::<Trap, destroyer>::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
    }
    let self_ = env as *mut WasmCapiTest;
    let fibo_wasm = WasmCapiTest::GetExportedFunction(self_, 0);
    // Aggressively reuse existing arrays. That's maybe not great coding
    // style, but this test intentionally ensures that it works if someone
    // insists on doing it.
    let mut recursive_args = rt::room!(vec<Val>);
    {
        rt::temp!(t_3, Val);
        Val::i32_(t_3.p(), x.wrapping_sub(1));
        vec::<Val>::make_Val(&raw mut recursive_args, t_3.live());
    }
    let _recursive_args = rt::guard(&raw mut recursive_args);
    let mut trap = Func::call(fibo_wasm, &raw const recursive_args, results);
    let _trap = rt::guard(&raw mut trap);
    let x1 = Val::i32__const(vec::<Val>::wasm_op_index_usize_9cb95(results, 0));
    {
        rt::temp!(t_4, Val);
        Val::i32_(t_4.p(), x.wrapping_sub(2));
        let a_5 = t_4.live();
        Val::op_assign(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut recursive_args, 0), a_5);
    }
    __Cr_unique_ptr_3dab3::<Trap, destroyer>::op_assign_unique_ptr_Trap_destroyer_ref(
        &raw mut trap,
        &mut rt::scoped(Func::call(fibo_wasm, &raw const recursive_args, results)).0,
    );
    let x2 = Val::i32__const(vec::<Val>::wasm_op_index_usize_9cb95(results, 0));
    {
        rt::temp!(t_6, Val);
        Val::i32_(t_6.p(), x1.wrapping_add(x2));
        let a_7 = t_6.live();
        Val::op_assign(vec::<Val>::wasm_op_index_usize_9cb95(results, 0), a_7);
    }
    __Cr_unique_ptr_3dab3::<Trap, destroyer>::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiTest_Recursion_Test {
    pub base: WasmCapiTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiTest_Recursion_Test_vtable {
    pub destroy: unsafe fn(*mut WasmCapiTest_Recursion_Test),
    pub delete: unsafe fn(*mut WasmCapiTest_Recursion_Test),
    pub SetUp: unsafe fn(*mut WasmCapiTest_Recursion_Test),
    pub TearDown: unsafe fn(*mut WasmCapiTest_Recursion_Test),
    pub TestBody: unsafe fn(*mut WasmCapiTest_Recursion_Test),
    pub Setup: unsafe fn(*mut WasmCapiTest_Recursion_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmCapiTest_Recursion_Test_VTABLE: rt::Const<(rt::VTable<WasmCapiTest_Recursion_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmCapiTest_Recursion_Test_vtable {
            destroy: WasmCapiTest_Recursion_Test::dtor,
            delete: |p0| unsafe {
                WasmCapiTest_Recursion_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: WasmCapiTest_Recursion_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WasmCapiTest_Recursion_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        // Build the following function:
        // int32 fibonacci_wasm(int32 arg0) {
        //   if (arg0 == 0) return 0;
        //   if (arg0 == 1) return 1;
        //   return fibonacci_c(arg0 - 1) + fibonacci_c(arg0 - 2);
        // }
        let fibo_c_index = WasmModuleBuilder::AddImport_FunctionSig_ptr(
            WasmCapiTest::builder(this as *mut WasmCapiTest),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"fibonacci_c".as_ptr(),
                __size_: 11,
                _of: std::marker::PhantomData,
            },
            WasmCapiTest::wasm_i_i_sig(this as *mut WasmCapiTest),
            basic_string_view::<i8, char_traits_i8>::new(),
            false,
            wasm_module_builder_import_encoding::kRegular,
        );
        // Muck with the parameter to ensure callers don't depend on its value.
        let mut code_fibo: [u8; 42] = [
            kExprLocalGet as u8,
            0,
            kExprI32Const as u8,
            (0i32 & ((1 << 7) - 1)) as u8,
            kExprI32Eq as u8,
            kExprIf as u8,
            kVoidCode,
            kExprI32Const as u8,
            (0i32 & ((1 << 7) - 1)) as u8,
            kExprReturn as u8,
            kExprEnd as u8,
            kExprLocalGet as u8,
            0,
            kExprI32Const as u8,
            (1i32 & ((1 << 7) - 1)) as u8,
            kExprI32Eq as u8,
            kExprIf as u8,
            kVoidCode,
            kExprI32Const as u8,
            (1i32 & ((1 << 7) - 1)) as u8,
            kExprReturn as u8,
            kExprEnd as u8,
            kExprLocalGet as u8,
            0,
            kExprI32Const as u8,
            (1i32 & ((1 << 7) - 1)) as u8,
            kExprI32Sub as u8,
            kExprLocalSet as u8,
            0,
            kExprLocalGet as u8,
            0,
            kExprCallFunction as u8,
            fibo_c_index as u8,
            kExprLocalGet as u8,
            0,
            kExprI32Const as u8,
            (1i32 & ((1 << 7) - 1)) as u8,
            kExprI32Sub as u8,
            kExprCallFunction as u8,
            fibo_c_index as u8,
            kExprI32Add as u8,
            kExprReturn as u8,
        ];
        WasmCapiTest::AddExportedFunction(
            this as *mut WasmCapiTest,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"fibonacci_wasm".as_ptr(),
                __size_: 14,
                _of: std::marker::PhantomData,
            },
            &raw mut code_fibo as *mut u8,
            size_of::<[u8; 42]>(),
            WasmCapiTest::wasm_i_i_sig(this as *mut WasmCapiTest),
        );
        let mut fibonacci = Func::make_void_ptr(
            WasmCapiTest::store(this as *mut WasmCapiTest),
            WasmCapiTest::cpp_i_i_sig(this as *mut WasmCapiTest),
            Some(FibonacciC),
            this as *mut rt::c_void,
            None,
        );
        let _fibonacci = rt::guard(&raw mut fibonacci);
        let mut imports = rt::room!(vec<*mut Extern>);
        vec::<*mut Extern>::make_Func_ptr(&raw mut imports, fibonacci.get());
        let _imports = rt::guard(&raw mut imports);
        WasmCapiTest::Instantiate(this as *mut WasmCapiTest, &raw mut imports);
        // Enough iterations to make it interesting, few enough to keep it fast.
        let mut args = rt::room!(vec<Val>);
        {
            rt::temp!(t_1, Val);
            Val::i32_(t_1.p(), 15);
            vec::<Val>::make_Val(&raw mut args, t_1.live());
        }
        let _args = rt::guard(&raw mut args);
        let mut results = rt::room!(vec<Val>);
        vec::<Val>::wasm_make_uninitialized_usize_b94ff(&raw mut results, 1);
        let _results = rt::guard(&raw mut results);
        let mut result = Func::call(
            WasmCapiTest::GetExportedFunction(this as *mut WasmCapiTest, 0),
            &raw const args,
            &raw mut results,
        );
        let _result = rt::guard(&raw mut result);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1415_2b251::<Trap, destroyer>(
                &raw mut gtest_ar,
                c"result".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const result,
                &std::ptr::null_mut::<rt::c_void>(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        154,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"610".as_ptr(),
                c"results[0].i32()".as_ptr(),
                &610,
                &Val::i32__const(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut results, 0)),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        155,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmCapiTest::ctor(this as *mut WasmCapiTest);
        (*this).base.base.vptr = &raw const WasmCapiTest_Recursion_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmCapiTest_Recursion_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmCapiTest_Recursion_Test_test_info_() {
    *WasmCapiTest_Recursion_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ec05);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmCapiTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Recursion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    126,
                );
                t_2.live()
            },
            GetTypeId_WasmCapiTest(),
            SuiteApiResolver::<WasmCapiTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                126,
            ),
            SuiteApiResolver::<WasmCapiTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                126,
            ),
            unique_ptr_ec05::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmCapiTest_Recursion_Test>>(TestFactoryImpl::<
                    WasmCapiTest_Recursion_Test,
                >::internal_new_1c7b4(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmCapiTest_Recursion_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmCapiTest::dtor(this as *mut WasmCapiTest); }
}

pub unsafe fn PlusOne(args: *const vec<Val>, results: *mut vec<Val>) -> __Cr_unique_ptr_3dab3<Trap, destroyer> {
    let a0 = Val::i32__const(vec::<Val>::wasm_op_index_usize_const_964e9(args, 0));
    {
        rt::temp!(t_1, Val);
        Val::i32_(t_1.p(), a0.wrapping_add(1));
        let a_2 = t_1.live();
        Val::op_assign(vec::<Val>::wasm_op_index_usize_9cb95(results, 0), a_2);
    }
    let a1 = Val::i64_(vec::<Val>::wasm_op_index_usize_const_964e9(args, 1));
    {
        rt::temp!(t_3, Val);
        Val::i64__isize(t_3.p(), a1.wrapping_add(1));
        let a_4 = t_3.live();
        Val::op_assign(vec::<Val>::wasm_op_index_usize_9cb95(results, 1), a_4);
    }
    let a2 = Val::f32__const(vec::<Val>::wasm_op_index_usize_const_964e9(args, 2));
    {
        rt::temp!(t_5, Val);
        Val::f32_(t_5.p(), a2 + 1.0);
        let a_6 = t_5.live();
        Val::op_assign(vec::<Val>::wasm_op_index_usize_9cb95(results, 2), a_6);
    }
    let a3 = Val::f64__const(vec::<Val>::wasm_op_index_usize_const_964e9(args, 3));
    {
        rt::temp!(t_7, Val);
        Val::f64_(t_7.p(), a3 + 1.0);
        let a_8 = t_7.live();
        Val::op_assign(vec::<Val>::wasm_op_index_usize_9cb95(results, 3), a_8);
    }
    {
        rt::temp!(t_11, __Cr_unique_ptr_3dab3<Ref, destroyer>);
        rt::temp!(t_9, Val);
        Val::ref__unique_ptr_Ref_destroyer_ref(t_9.p(), {
            *t_11.p() = Ref::copy(Val::ref_(vec::<Val>::wasm_op_index_usize_const_964e9(args, 4)));
            t_11.live()
        });
        let a_10 = t_9.live();
        Val::op_assign(vec::<Val>::wasm_op_index_usize_9cb95(results, 4), a_10);
    } // No +1 for Refs.
    __Cr_unique_ptr_3dab3::<Trap, destroyer>::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
}

pub unsafe fn PlusOneWithManyArgs(
    args: *const vec<Val>,
    results: *mut vec<Val>,
) -> __Cr_unique_ptr_3dab3<Trap, destroyer> {
    let a0 = Val::i32__const(vec::<Val>::wasm_op_index_usize_const_964e9(args, 0));
    {
        rt::temp!(t_1, Val);
        Val::i32_(t_1.p(), a0.wrapping_add(1));
        let a_2 = t_1.live();
        Val::op_assign(vec::<Val>::wasm_op_index_usize_9cb95(results, 0), a_2);
    }
    let a1 = Val::i64_(vec::<Val>::wasm_op_index_usize_const_964e9(args, 1));
    {
        rt::temp!(t_3, Val);
        Val::i64__isize(t_3.p(), a1.wrapping_add(1));
        let a_4 = t_3.live();
        Val::op_assign(vec::<Val>::wasm_op_index_usize_9cb95(results, 1), a_4);
    }
    let a2 = Val::f32__const(vec::<Val>::wasm_op_index_usize_const_964e9(args, 2));
    {
        rt::temp!(t_5, Val);
        Val::f32_(t_5.p(), a2 + 1.0);
        let a_6 = t_5.live();
        Val::op_assign(vec::<Val>::wasm_op_index_usize_9cb95(results, 2), a_6);
    }
    let a3 = Val::f64__const(vec::<Val>::wasm_op_index_usize_const_964e9(args, 3));
    {
        rt::temp!(t_7, Val);
        Val::f64_(t_7.p(), a3 + 1.0);
        let a_8 = t_7.live();
        Val::op_assign(vec::<Val>::wasm_op_index_usize_9cb95(results, 3), a_8);
    }
    {
        rt::temp!(t_11, __Cr_unique_ptr_3dab3<Ref, destroyer>);
        rt::temp!(t_9, Val);
        Val::ref__unique_ptr_Ref_destroyer_ref(t_9.p(), {
            *t_11.p() = Ref::copy(Val::ref_(vec::<Val>::wasm_op_index_usize_const_964e9(args, 4)));
            t_11.live()
        });
        let a_10 = t_9.live();
        Val::op_assign(vec::<Val>::wasm_op_index_usize_9cb95(results, 4), a_10);
    } // No +1 for Refs.
    let a5 = Val::i32__const(vec::<Val>::wasm_op_index_usize_const_964e9(args, 5));
    {
        rt::temp!(t_12, Val);
        Val::i32_(t_12.p(), a5.wrapping_add(1));
        let a_13 = t_12.live();
        Val::op_assign(vec::<Val>::wasm_op_index_usize_9cb95(results, 5), a_13);
    }
    let a6 = Val::i64_(vec::<Val>::wasm_op_index_usize_const_964e9(args, 6));
    {
        rt::temp!(t_14, Val);
        Val::i64__isize(t_14.p(), a6.wrapping_add(1));
        let a_15 = t_14.live();
        Val::op_assign(vec::<Val>::wasm_op_index_usize_9cb95(results, 6), a_15);
    }
    let a7 = Val::f32__const(vec::<Val>::wasm_op_index_usize_const_964e9(args, 7));
    {
        rt::temp!(t_16, Val);
        Val::f32_(t_16.p(), a7 + 1.0);
        let a_17 = t_16.live();
        Val::op_assign(vec::<Val>::wasm_op_index_usize_9cb95(results, 7), a_17);
    }
    let a8 = Val::f64__const(vec::<Val>::wasm_op_index_usize_const_964e9(args, 8));
    {
        rt::temp!(t_18, Val);
        Val::f64_(t_18.p(), a8 + 1.0);
        let a_19 = t_18.live();
        Val::op_assign(vec::<Val>::wasm_op_index_usize_9cb95(results, 8), a_19);
    }
    let a9 = Val::i32__const(vec::<Val>::wasm_op_index_usize_const_964e9(args, 9));
    {
        rt::temp!(t_20, Val);
        Val::i32_(t_20.p(), a9.wrapping_add(1));
        let a_21 = t_20.live();
        Val::op_assign(vec::<Val>::wasm_op_index_usize_9cb95(results, 9), a_21);
    }
    let a10 = Val::i64_(vec::<Val>::wasm_op_index_usize_const_964e9(args, 10));
    {
        rt::temp!(t_22, Val);
        Val::i64__isize(t_22.p(), a10.wrapping_add(1));
        let a_23 = t_22.live();
        Val::op_assign(vec::<Val>::wasm_op_index_usize_9cb95(results, 10), a_23);
    }
    let a11 = Val::f32__const(vec::<Val>::wasm_op_index_usize_const_964e9(args, 11));
    {
        rt::temp!(t_24, Val);
        Val::f32_(t_24.p(), a11 + 1.0);
        let a_25 = t_24.live();
        Val::op_assign(vec::<Val>::wasm_op_index_usize_9cb95(results, 11), a_25);
    }
    let a12 = Val::f64__const(vec::<Val>::wasm_op_index_usize_const_964e9(args, 12));
    {
        rt::temp!(t_26, Val);
        Val::f64_(t_26.p(), a12 + 1.0);
        let a_27 = t_26.live();
        Val::op_assign(vec::<Val>::wasm_op_index_usize_9cb95(results, 12), a_27);
    }
    let a13 = Val::i32__const(vec::<Val>::wasm_op_index_usize_const_964e9(args, 13));
    {
        rt::temp!(t_28, Val);
        Val::i32_(t_28.p(), a13.wrapping_add(1));
        let a_29 = t_28.live();
        Val::op_assign(vec::<Val>::wasm_op_index_usize_9cb95(results, 13), a_29);
    }
    __Cr_unique_ptr_3dab3::<Trap, destroyer>::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiTest_DirectCallCapiFunction_Test {
    pub base: WasmCapiTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiTest_DirectCallCapiFunction_Test_vtable {
    pub destroy: unsafe fn(*mut WasmCapiTest_DirectCallCapiFunction_Test),
    pub delete: unsafe fn(*mut WasmCapiTest_DirectCallCapiFunction_Test),
    pub SetUp: unsafe fn(*mut WasmCapiTest_DirectCallCapiFunction_Test),
    pub TearDown: unsafe fn(*mut WasmCapiTest_DirectCallCapiFunction_Test),
    pub TestBody: unsafe fn(*mut WasmCapiTest_DirectCallCapiFunction_Test),
    pub Setup: unsafe fn(*mut WasmCapiTest_DirectCallCapiFunction_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmCapiTest_DirectCallCapiFunction_Test_VTABLE: rt::Const<(
    rt::VTable<WasmCapiTest_DirectCallCapiFunction_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmCapiTest_DirectCallCapiFunction_Test_vtable {
        destroy: WasmCapiTest_DirectCallCapiFunction_Test::dtor,
        delete: |p0| unsafe {
            WasmCapiTest_DirectCallCapiFunction_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmCapiTest_DirectCallCapiFunction_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmCapiTest_DirectCallCapiFunction_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut cpp_sig: __Cr_unique_ptr_3dab3<FuncType, destroyer> = {
            rt::temp!(t_3, __Cr_unique_ptr_3dab3<ValType, destroyer>);
            rt::temp!(t_4, __Cr_unique_ptr_3dab3<ValType, destroyer>);
            rt::temp!(t_5, __Cr_unique_ptr_3dab3<ValType, destroyer>);
            rt::temp!(t_6, __Cr_unique_ptr_3dab3<ValType, destroyer>);
            rt::temp!(t_7, __Cr_unique_ptr_3dab3<ValType, destroyer>);
            rt::temp!(t_1, vec_unique_ptr_ValType_destroyer);
            rt::temp!(t_8, __Cr_unique_ptr_3dab3<ValType, destroyer>);
            rt::temp!(t_9, __Cr_unique_ptr_3dab3<ValType, destroyer>);
            rt::temp!(t_10, __Cr_unique_ptr_3dab3<ValType, destroyer>);
            rt::temp!(t_11, __Cr_unique_ptr_3dab3<ValType, destroyer>);
            rt::temp!(t_12, __Cr_unique_ptr_3dab3<ValType, destroyer>);
            rt::temp!(t_2, vec_unique_ptr_ValType_destroyer);
            vec_unique_ptr_ValType_destroyer::make_2be5(
                t_1.p(),
                {
                    *t_3.p() = ValType::make(val_kind::I32);
                    t_3.live()
                },
                {
                    *t_4.p() = ValType::make(val_kind::I64);
                    t_4.live()
                },
                {
                    *t_5.p() = ValType::make(val_kind::F32);
                    t_5.live()
                },
                {
                    *t_6.p() = ValType::make(val_kind::F64);
                    t_6.live()
                },
                {
                    *t_7.p() = ValType::make(val_kind::EXTERNREF);
                    t_7.live()
                },
            );
            FuncType::make(t_1.live(), {
                vec_unique_ptr_ValType_destroyer::make_2be5(
                    t_2.p(),
                    {
                        *t_8.p() = ValType::make(val_kind::I32);
                        t_8.live()
                    },
                    {
                        *t_9.p() = ValType::make(val_kind::I64);
                        t_9.live()
                    },
                    {
                        *t_10.p() = ValType::make(val_kind::F32);
                        t_10.live()
                    },
                    {
                        *t_11.p() = ValType::make(val_kind::F64);
                        t_11.live()
                    },
                    {
                        *t_12.p() = ValType::make(val_kind::EXTERNREF);
                        t_12.live()
                    },
                );
                t_2.live()
            })
        };
        let _cpp_sig = rt::guard(&raw mut cpp_sig);
        let mut func = Func::make(WasmCapiTest::store(this as *mut WasmCapiTest), cpp_sig.get(), Some(PlusOne));
        let _func = rt::guard(&raw mut func);
        let mut imports = rt::room!(vec<*mut Extern>);
        vec::<*mut Extern>::make_Func_ptr(&raw mut imports, func.get());
        let _imports = rt::guard(&raw mut imports);
        let mut wasm_types: [ValueType; 10] = [
            kWasmI32.to_ValueType(),
            kWasmI64.to_ValueType(),
            kWasmF32.to_ValueType(),
            kWasmF64.to_ValueType(),
            kWasmExternRef.base.to_ValueType(),
            kWasmI32.to_ValueType(),
            kWasmI64.to_ValueType(),
            kWasmF32.to_ValueType(),
            kWasmF64.to_ValueType(),
            kWasmExternRef.base.to_ValueType(),
        ];
        let wasm_sig = Signature::<ValueType>::new(5, 5, &raw mut wasm_types as *const ValueType);
        let func_index = WasmModuleBuilder::AddImport_FunctionSig_ptr(
            WasmCapiTest::builder(this as *mut WasmCapiTest),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"func".as_ptr(),
                __size_: 4,
                _of: std::marker::PhantomData,
            },
            &raw const wasm_sig,
            basic_string_view::<i8, char_traits_i8>::new(),
            false,
            wasm_module_builder_import_encoding::kRegular,
        ) as i32;
        WasmModuleBuilder::ExportImportedFunction(
            WasmCapiTest::builder(this as *mut WasmCapiTest),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"func".as_ptr(),
                __size_: 4,
                _of: std::marker::PhantomData,
            },
            func_index,
        );
        WasmCapiTest::Instantiate(this as *mut WasmCapiTest, &raw mut imports);
        let a0: i32 = 42;
        let a1: isize = 0x1234c0ffee;
        let a2 = 1234.5f64 as f32;
        let a3: f64 = 123.45;
        let mut args = rt::room!(vec<Val>);
        {
            rt::temp!(t_13, Val);
            rt::temp!(t_14, Val);
            rt::temp!(t_15, Val);
            rt::temp!(t_16, Val);
            rt::temp!(t_18, __Cr_unique_ptr_3dab3<Func, destroyer>);
            rt::temp!(t_19, __Cr_unique_ptr_3dab3<Ref, destroyer>);
            rt::temp!(t_17, Val);
            Val::i32_(t_13.p(), a0);
            vec::<Val>::make_Val_Val_Val_Val_Val(
                &raw mut args,
                t_13.live(),
                {
                    Val::i64__isize(t_14.p(), a1);
                    t_14.live()
                },
                {
                    Val::f32_(t_15.p(), a2);
                    t_15.live()
                },
                {
                    Val::f64_(t_16.p(), a3);
                    t_16.live()
                },
                {
                    Val::ref__unique_ptr_Ref_destroyer_ref(t_17.p(), {
                        *t_18.p() = Func::copy(func.op_arrow());
                        *t_19.p() = __Cr_unique_ptr_3dab3::<Ref, destroyer>::__Cr_new_T_192_d4ff1::<Func>(t_18.live());
                        t_19.live()
                    });
                    t_17.live()
                },
            );
        }
        let _args = rt::guard(&raw mut args);
        let mut results = rt::room!(vec<Val>);
        vec::<Val>::wasm_make_uninitialized_usize_b94ff(&raw mut results, 5);
        let _results = rt::guard(&raw mut results);
        // Test that {func} can be called directly.
        let mut trap = Func::call(func.op_arrow(), &raw const args, &raw mut results);
        let _trap = rt::guard(&raw mut trap);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1415_017fb::<Trap>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"trap".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const trap,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_20, Message);
                    rt::temp!(t_22, AssertHelper);
                    Message::ctor(t_20.p());
                    let a_21 = t_20.live() as *const Message;
                    AssertHelper::ctor(
                        t_22.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        235,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_22.live(), a_21);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"a0 + 1".as_ptr(),
                c"results[0].i32()".as_ptr(),
                &a0.wrapping_add(1),
                &Val::i32__const(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut results, 0)),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_23, Message);
                    rt::temp!(t_25, AssertHelper);
                    Message::ctor(t_23.p());
                    let a_24 = t_23.live() as *const Message;
                    AssertHelper::ctor(
                        t_25.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        236,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_25.live(), a_24);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare(
                &raw mut gtest_ar,
                c"a1 + 1".as_ptr(),
                c"results[1].i64()".as_ptr(),
                a1.wrapping_add(1),
                Val::i64_(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut results, 1)),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_26, Message);
                    rt::temp!(t_28, AssertHelper);
                    Message::ctor(t_26.p());
                    let a_27 = t_26.live() as *const Message;
                    AssertHelper::ctor(
                        t_28.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        237,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_28.live(), a_27);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_f32_f32(
                &raw mut gtest_ar,
                c"a2 + 1".as_ptr(),
                c"results[2].f32()".as_ptr(),
                &(a2 + 1.0),
                &Val::f32__const(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut results, 2)),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_29, Message);
                    rt::temp!(t_31, AssertHelper);
                    Message::ctor(t_29.p());
                    let a_30 = t_29.live() as *const Message;
                    AssertHelper::ctor(
                        t_31.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        238,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_31.live(), a_30);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_f64_f64(
                &raw mut gtest_ar,
                c"a3 + 1".as_ptr(),
                c"results[3].f64()".as_ptr(),
                &(a3 + 1.0),
                &Val::f64__const(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut results, 3)),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_32, Message);
                    rt::temp!(t_34, AssertHelper);
                    Message::ctor(t_32.p());
                    let a_33 = t_32.live() as *const Message;
                    AssertHelper::ctor(
                        t_34.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        239,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_34.live(), a_33);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Ref::same(
                    func.op_arrow() as *const Ref,
                    Val::ref_(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut results, 4)),
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_35, Message);
                    rt::temp!(t_38, basic_string<i8>);
                    rt::temp!(t_37, AssertHelper);
                    Message::ctor(t_35.p());
                    let a_36 = t_35.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_37.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                            __size_: 38,
                            _of: std::marker::PhantomData,
                        },
                        240,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_38.p(),
                                &raw const gtest_are_.assertion_result,
                                c"func->same(results[4].ref())".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_38.live()
                        }),
                    );
                    AssertHelper::op_assign(t_37.live(), a_36);
                }
            }
        }
        // Test that {func} can be called after import/export round-tripping.
        __Cr_unique_ptr_3dab3::<Trap, destroyer>::op_assign_unique_ptr_Trap_destroyer_ref(
            &raw mut trap,
            &mut rt::scoped(Func::call(
                WasmCapiTest::GetExportedFunction(this as *mut WasmCapiTest, 0),
                &raw const args,
                &raw mut results,
            ))
            .0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1415_017fb::<Trap>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"trap".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const trap,
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_39, Message);
                    rt::temp!(t_41, AssertHelper);
                    Message::ctor(t_39.p());
                    let a_40 = t_39.live() as *const Message;
                    AssertHelper::ctor(
                        t_41.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        244,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_41.live(), a_40);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"a0 + 1".as_ptr(),
                c"results[0].i32()".as_ptr(),
                &a0.wrapping_add(1),
                &Val::i32__const(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut results, 0)),
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_42, Message);
                    rt::temp!(t_44, AssertHelper);
                    Message::ctor(t_42.p());
                    let a_43 = t_42.live() as *const Message;
                    AssertHelper::ctor(
                        t_44.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        245,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_44.live(), a_43);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare(
                &raw mut gtest_ar,
                c"a1 + 1".as_ptr(),
                c"results[1].i64()".as_ptr(),
                a1.wrapping_add(1),
                Val::i64_(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut results, 1)),
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_45, Message);
                    rt::temp!(t_47, AssertHelper);
                    Message::ctor(t_45.p());
                    let a_46 = t_45.live() as *const Message;
                    AssertHelper::ctor(
                        t_47.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        246,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_47.live(), a_46);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_f32_f32(
                &raw mut gtest_ar,
                c"a2 + 1".as_ptr(),
                c"results[2].f32()".as_ptr(),
                &(a2 + 1.0),
                &Val::f32__const(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut results, 2)),
            );
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_48, Message);
                    rt::temp!(t_50, AssertHelper);
                    Message::ctor(t_48.p());
                    let a_49 = t_48.live() as *const Message;
                    AssertHelper::ctor(
                        t_50.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        247,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_50.live(), a_49);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_f64_f64(
                &raw mut gtest_ar,
                c"a3 + 1".as_ptr(),
                c"results[3].f64()".as_ptr(),
                &(a3 + 1.0),
                &Val::f64__const(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut results, 3)),
            );
            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_51, Message);
                    rt::temp!(t_53, AssertHelper);
                    Message::ctor(t_51.p());
                    let a_52 = t_51.live() as *const Message;
                    AssertHelper::ctor(
                        t_53.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        248,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_53.live(), a_52);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Ref::same(
                    func.op_arrow() as *const Ref,
                    Val::ref_(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut results, 4)),
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_54, Message);
                    rt::temp!(t_57, basic_string<i8>);
                    rt::temp!(t_56, AssertHelper);
                    Message::ctor(t_54.p());
                    let a_55 = t_54.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_56.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                            __size_: 38,
                            _of: std::marker::PhantomData,
                        },
                        249,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_57.p(),
                                &raw const gtest_are_.assertion_result,
                                c"func->same(results[4].ref())".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_57.live()
                        }),
                    );
                    AssertHelper::op_assign(t_56.live(), a_55);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmCapiTest::ctor(this as *mut WasmCapiTest);
        (*this).base.base.vptr =
            &raw const WasmCapiTest_DirectCallCapiFunction_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmCapiTest_DirectCallCapiFunction_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmCapiTest_DirectCallCapiFunction_Test_test_info_() {
    *WasmCapiTest_DirectCallCapiFunction_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, __Cr_unique_ptr_1cb9_41cb9);
            <basic_string<i8>>::ctor_0(t_1.p(), c"WasmCapiTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"DirectCallCapiFunction".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        205,
                    );
                    t_2.live()
                },
                GetTypeId_WasmCapiTest(),
                SuiteApiResolver::<WasmCapiTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                    205,
                ),
                SuiteApiResolver::<WasmCapiTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                    205,
                ),
                __Cr_unique_ptr_1cb9_41cb9::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmCapiTest_DirectCallCapiFunction_Test>>(
                        TestFactoryImpl::<WasmCapiTest_DirectCallCapiFunction_Test>::internal_new_f256c(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl WasmCapiTest_DirectCallCapiFunction_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmCapiTest::dtor(this as *mut WasmCapiTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiTest_DirectCallCapiFunctionWithManyArgs_Test {
    pub base: WasmCapiTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiTest_DirectCallCapiFunctionWithManyArgs_Test_vtable {
    pub destroy: unsafe fn(*mut WasmCapiTest_DirectCallCapiFunctionWithManyArgs_Test),
    pub delete: unsafe fn(*mut WasmCapiTest_DirectCallCapiFunctionWithManyArgs_Test),
    pub SetUp: unsafe fn(*mut WasmCapiTest_DirectCallCapiFunctionWithManyArgs_Test),
    pub TearDown: unsafe fn(*mut WasmCapiTest_DirectCallCapiFunctionWithManyArgs_Test),
    pub TestBody: unsafe fn(*mut WasmCapiTest_DirectCallCapiFunctionWithManyArgs_Test),
    pub Setup:
        unsafe fn(*mut WasmCapiTest_DirectCallCapiFunctionWithManyArgs_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmCapiTest_DirectCallCapiFunctionWithManyArgs_Test_VTABLE: rt::Const<(
    rt::VTable<WasmCapiTest_DirectCallCapiFunctionWithManyArgs_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmCapiTest_DirectCallCapiFunctionWithManyArgs_Test_vtable {
        destroy: WasmCapiTest_DirectCallCapiFunctionWithManyArgs_Test::dtor,
        delete: |p0| unsafe {
            WasmCapiTest_DirectCallCapiFunctionWithManyArgs_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmCapiTest_DirectCallCapiFunctionWithManyArgs_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmCapiTest_DirectCallCapiFunctionWithManyArgs_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        // Test with many arguments to make sure that CWasmArgumentsPacker won't use
        // its buffer-on-stack optimization.
        let mut cpp_sig: __Cr_unique_ptr_3dab3<FuncType, destroyer> = {
            rt::temp!(t_3, __Cr_unique_ptr_3dab3<ValType, destroyer>);
            rt::temp!(t_4, __Cr_unique_ptr_3dab3<ValType, destroyer>);
            rt::temp!(t_5, __Cr_unique_ptr_3dab3<ValType, destroyer>);
            rt::temp!(t_6, __Cr_unique_ptr_3dab3<ValType, destroyer>);
            rt::temp!(t_7, __Cr_unique_ptr_3dab3<ValType, destroyer>);
            rt::temp!(t_8, __Cr_unique_ptr_3dab3<ValType, destroyer>);
            rt::temp!(t_9, __Cr_unique_ptr_3dab3<ValType, destroyer>);
            rt::temp!(t_10, __Cr_unique_ptr_3dab3<ValType, destroyer>);
            rt::temp!(t_11, __Cr_unique_ptr_3dab3<ValType, destroyer>);
            rt::temp!(t_12, __Cr_unique_ptr_3dab3<ValType, destroyer>);
            rt::temp!(t_13, __Cr_unique_ptr_3dab3<ValType, destroyer>);
            rt::temp!(t_14, __Cr_unique_ptr_3dab3<ValType, destroyer>);
            rt::temp!(t_15, __Cr_unique_ptr_3dab3<ValType, destroyer>);
            rt::temp!(t_16, __Cr_unique_ptr_3dab3<ValType, destroyer>);
            rt::temp!(t_1, vec_unique_ptr_ValType_destroyer);
            rt::temp!(t_17, __Cr_unique_ptr_3dab3<ValType, destroyer>);
            rt::temp!(t_18, __Cr_unique_ptr_3dab3<ValType, destroyer>);
            rt::temp!(t_19, __Cr_unique_ptr_3dab3<ValType, destroyer>);
            rt::temp!(t_20, __Cr_unique_ptr_3dab3<ValType, destroyer>);
            rt::temp!(t_21, __Cr_unique_ptr_3dab3<ValType, destroyer>);
            rt::temp!(t_22, __Cr_unique_ptr_3dab3<ValType, destroyer>);
            rt::temp!(t_23, __Cr_unique_ptr_3dab3<ValType, destroyer>);
            rt::temp!(t_24, __Cr_unique_ptr_3dab3<ValType, destroyer>);
            rt::temp!(t_25, __Cr_unique_ptr_3dab3<ValType, destroyer>);
            rt::temp!(t_26, __Cr_unique_ptr_3dab3<ValType, destroyer>);
            rt::temp!(t_27, __Cr_unique_ptr_3dab3<ValType, destroyer>);
            rt::temp!(t_28, __Cr_unique_ptr_3dab3<ValType, destroyer>);
            rt::temp!(t_29, __Cr_unique_ptr_3dab3<ValType, destroyer>);
            rt::temp!(t_30, __Cr_unique_ptr_3dab3<ValType, destroyer>);
            rt::temp!(t_2, vec_unique_ptr_ValType_destroyer);
            vec_unique_ptr_ValType_destroyer::make_df98(
                t_1.p(),
                {
                    *t_3.p() = ValType::make(val_kind::I32);
                    t_3.live()
                },
                {
                    *t_4.p() = ValType::make(val_kind::I64);
                    t_4.live()
                },
                {
                    *t_5.p() = ValType::make(val_kind::F32);
                    t_5.live()
                },
                {
                    *t_6.p() = ValType::make(val_kind::F64);
                    t_6.live()
                },
                {
                    *t_7.p() = ValType::make(val_kind::EXTERNREF);
                    t_7.live()
                },
                {
                    *t_8.p() = ValType::make(val_kind::I32);
                    t_8.live()
                },
                {
                    *t_9.p() = ValType::make(val_kind::I64);
                    t_9.live()
                },
                {
                    *t_10.p() = ValType::make(val_kind::F32);
                    t_10.live()
                },
                {
                    *t_11.p() = ValType::make(val_kind::F64);
                    t_11.live()
                },
                {
                    *t_12.p() = ValType::make(val_kind::I32);
                    t_12.live()
                },
                {
                    *t_13.p() = ValType::make(val_kind::I64);
                    t_13.live()
                },
                {
                    *t_14.p() = ValType::make(val_kind::F32);
                    t_14.live()
                },
                {
                    *t_15.p() = ValType::make(val_kind::F64);
                    t_15.live()
                },
                {
                    *t_16.p() = ValType::make(val_kind::I32);
                    t_16.live()
                },
            );
            FuncType::make(t_1.live(), {
                vec_unique_ptr_ValType_destroyer::make_df98(
                    t_2.p(),
                    {
                        *t_17.p() = ValType::make(val_kind::I32);
                        t_17.live()
                    },
                    {
                        *t_18.p() = ValType::make(val_kind::I64);
                        t_18.live()
                    },
                    {
                        *t_19.p() = ValType::make(val_kind::F32);
                        t_19.live()
                    },
                    {
                        *t_20.p() = ValType::make(val_kind::F64);
                        t_20.live()
                    },
                    {
                        *t_21.p() = ValType::make(val_kind::EXTERNREF);
                        t_21.live()
                    },
                    {
                        *t_22.p() = ValType::make(val_kind::I32);
                        t_22.live()
                    },
                    {
                        *t_23.p() = ValType::make(val_kind::I64);
                        t_23.live()
                    },
                    {
                        *t_24.p() = ValType::make(val_kind::F32);
                        t_24.live()
                    },
                    {
                        *t_25.p() = ValType::make(val_kind::F64);
                        t_25.live()
                    },
                    {
                        *t_26.p() = ValType::make(val_kind::I32);
                        t_26.live()
                    },
                    {
                        *t_27.p() = ValType::make(val_kind::I64);
                        t_27.live()
                    },
                    {
                        *t_28.p() = ValType::make(val_kind::F32);
                        t_28.live()
                    },
                    {
                        *t_29.p() = ValType::make(val_kind::F64);
                        t_29.live()
                    },
                    {
                        *t_30.p() = ValType::make(val_kind::I32);
                        t_30.live()
                    },
                );
                t_2.live()
            })
        };
        let _cpp_sig = rt::guard(&raw mut cpp_sig);
        let mut func =
            Func::make(WasmCapiTest::store(this as *mut WasmCapiTest), cpp_sig.get(), Some(PlusOneWithManyArgs));
        let _func = rt::guard(&raw mut func);
        let mut imports = rt::room!(vec<*mut Extern>);
        vec::<*mut Extern>::make_Func_ptr(&raw mut imports, func.get());
        let _imports = rt::guard(&raw mut imports);
        let mut wasm_types: [ValueType; 28] = [
            kWasmI32.to_ValueType(),
            kWasmI64.to_ValueType(),
            kWasmF32.to_ValueType(),
            kWasmF64.to_ValueType(),
            kWasmExternRef.base.to_ValueType(),
            kWasmI32.to_ValueType(),
            kWasmI64.to_ValueType(),
            kWasmF32.to_ValueType(),
            kWasmF64.to_ValueType(),
            kWasmI32.to_ValueType(),
            kWasmI64.to_ValueType(),
            kWasmF32.to_ValueType(),
            kWasmF64.to_ValueType(),
            kWasmI32.to_ValueType(),
            kWasmI32.to_ValueType(),
            kWasmI64.to_ValueType(),
            kWasmF32.to_ValueType(),
            kWasmF64.to_ValueType(),
            kWasmExternRef.base.to_ValueType(),
            kWasmI32.to_ValueType(),
            kWasmI64.to_ValueType(),
            kWasmF32.to_ValueType(),
            kWasmF64.to_ValueType(),
            kWasmI32.to_ValueType(),
            kWasmI64.to_ValueType(),
            kWasmF32.to_ValueType(),
            kWasmF64.to_ValueType(),
            kWasmI32.to_ValueType(),
        ];
        let wasm_sig = Signature::<ValueType>::new(14, 14, &raw mut wasm_types as *const ValueType);
        let func_index = WasmModuleBuilder::AddImport_FunctionSig_ptr(
            WasmCapiTest::builder(this as *mut WasmCapiTest),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"func".as_ptr(),
                __size_: 4,
                _of: std::marker::PhantomData,
            },
            &raw const wasm_sig,
            basic_string_view::<i8, char_traits_i8>::new(),
            false,
            wasm_module_builder_import_encoding::kRegular,
        ) as i32;
        WasmModuleBuilder::ExportImportedFunction(
            WasmCapiTest::builder(this as *mut WasmCapiTest),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"func".as_ptr(),
                __size_: 4,
                _of: std::marker::PhantomData,
            },
            func_index,
        );
        WasmCapiTest::Instantiate(this as *mut WasmCapiTest, &raw mut imports);
        let a0: i32 = 42;
        let a1: isize = 0x1234c0ffee;
        let a2 = 1234.5f64 as f32;
        let a3: f64 = 123.45;
        let mut args = rt::room!(vec<Val>);
        {
            rt::temp!(t_31, Val);
            rt::temp!(t_32, Val);
            rt::temp!(t_33, Val);
            rt::temp!(t_34, Val);
            rt::temp!(t_45, __Cr_unique_ptr_3dab3<Func, destroyer>);
            rt::temp!(t_46, __Cr_unique_ptr_3dab3<Ref, destroyer>);
            rt::temp!(t_35, Val);
            rt::temp!(t_36, Val);
            rt::temp!(t_37, Val);
            rt::temp!(t_38, Val);
            rt::temp!(t_39, Val);
            rt::temp!(t_40, Val);
            rt::temp!(t_41, Val);
            rt::temp!(t_42, Val);
            rt::temp!(t_43, Val);
            rt::temp!(t_44, Val);
            Val::i32_(t_31.p(), a0);
            vec::<Val>::make_Val_Val_Val_Val_78f0(
                &raw mut args,
                t_31.live(),
                {
                    Val::i64__isize(t_32.p(), a1);
                    t_32.live()
                },
                {
                    Val::f32_(t_33.p(), a2);
                    t_33.live()
                },
                {
                    Val::f64_(t_34.p(), a3);
                    t_34.live()
                },
                {
                    Val::ref__unique_ptr_Ref_destroyer_ref(t_35.p(), {
                        *t_45.p() = Func::copy(func.op_arrow());
                        *t_46.p() = __Cr_unique_ptr_3dab3::<Ref, destroyer>::__Cr_new_T_192_d4ff1::<Func>(t_45.live());
                        t_46.live()
                    });
                    t_35.live()
                },
                {
                    Val::i32_(t_36.p(), a0);
                    t_36.live()
                },
                {
                    Val::i64__isize(t_37.p(), a1);
                    t_37.live()
                },
                {
                    Val::f32_(t_38.p(), a2);
                    t_38.live()
                },
                {
                    Val::f64_(t_39.p(), a3);
                    t_39.live()
                },
                {
                    Val::i32_(t_40.p(), a0);
                    t_40.live()
                },
                {
                    Val::i64__isize(t_41.p(), a1);
                    t_41.live()
                },
                {
                    Val::f32_(t_42.p(), a2);
                    t_42.live()
                },
                {
                    Val::f64_(t_43.p(), a3);
                    t_43.live()
                },
                {
                    Val::i32_(t_44.p(), a0);
                    t_44.live()
                },
            );
        }
        let _args = rt::guard(&raw mut args);
        let mut results = rt::room!(vec<Val>);
        vec::<Val>::wasm_make_uninitialized_usize_b94ff(&raw mut results, 14);
        let _results = rt::guard(&raw mut results);
        // Test that {func} can be called directly.
        let mut trap = Func::call(func.op_arrow(), &raw const args, &raw mut results);
        let _trap = rt::guard(&raw mut trap);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1415_017fb::<Trap>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"trap".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const trap,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_47, Message);
                    rt::temp!(t_49, AssertHelper);
                    Message::ctor(t_47.p());
                    let a_48 = t_47.live() as *const Message;
                    AssertHelper::ctor(
                        t_49.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        308,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_49.live(), a_48);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"a0 + 1".as_ptr(),
                c"results[0].i32()".as_ptr(),
                &a0.wrapping_add(1),
                &Val::i32__const(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut results, 0)),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_50, Message);
                    rt::temp!(t_52, AssertHelper);
                    Message::ctor(t_50.p());
                    let a_51 = t_50.live() as *const Message;
                    AssertHelper::ctor(
                        t_52.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        309,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_52.live(), a_51);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare(
                &raw mut gtest_ar,
                c"a1 + 1".as_ptr(),
                c"results[1].i64()".as_ptr(),
                a1.wrapping_add(1),
                Val::i64_(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut results, 1)),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_53, Message);
                    rt::temp!(t_55, AssertHelper);
                    Message::ctor(t_53.p());
                    let a_54 = t_53.live() as *const Message;
                    AssertHelper::ctor(
                        t_55.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        310,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_55.live(), a_54);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_f32_f32(
                &raw mut gtest_ar,
                c"a2 + 1".as_ptr(),
                c"results[2].f32()".as_ptr(),
                &(a2 + 1.0),
                &Val::f32__const(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut results, 2)),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_56, Message);
                    rt::temp!(t_58, AssertHelper);
                    Message::ctor(t_56.p());
                    let a_57 = t_56.live() as *const Message;
                    AssertHelper::ctor(
                        t_58.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        311,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_58.live(), a_57);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_f64_f64(
                &raw mut gtest_ar,
                c"a3 + 1".as_ptr(),
                c"results[3].f64()".as_ptr(),
                &(a3 + 1.0),
                &Val::f64__const(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut results, 3)),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_59, Message);
                    rt::temp!(t_61, AssertHelper);
                    Message::ctor(t_59.p());
                    let a_60 = t_59.live() as *const Message;
                    AssertHelper::ctor(
                        t_61.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        312,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_61.live(), a_60);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Ref::same(
                    func.op_arrow() as *const Ref,
                    Val::ref_(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut results, 4)),
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_62, Message);
                    rt::temp!(t_65, basic_string<i8>);
                    rt::temp!(t_64, AssertHelper);
                    Message::ctor(t_62.p());
                    let a_63 = t_62.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_64.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                            __size_: 38,
                            _of: std::marker::PhantomData,
                        },
                        313,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_65.p(),
                                &raw const gtest_are_.assertion_result,
                                c"func->same(results[4].ref())".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_65.live()
                        }),
                    );
                    AssertHelper::op_assign(t_64.live(), a_63);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"a0 + 1".as_ptr(),
                c"results[5].i32()".as_ptr(),
                &a0.wrapping_add(1),
                &Val::i32__const(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut results, 5)),
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_66, Message);
                    rt::temp!(t_68, AssertHelper);
                    Message::ctor(t_66.p());
                    let a_67 = t_66.live() as *const Message;
                    AssertHelper::ctor(
                        t_68.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        314,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_68.live(), a_67);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare(
                &raw mut gtest_ar,
                c"a1 + 1".as_ptr(),
                c"results[6].i64()".as_ptr(),
                a1.wrapping_add(1),
                Val::i64_(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut results, 6)),
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_69, Message);
                    rt::temp!(t_71, AssertHelper);
                    Message::ctor(t_69.p());
                    let a_70 = t_69.live() as *const Message;
                    AssertHelper::ctor(
                        t_71.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        315,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_71.live(), a_70);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_f32_f32(
                &raw mut gtest_ar,
                c"a2 + 1".as_ptr(),
                c"results[7].f32()".as_ptr(),
                &(a2 + 1.0),
                &Val::f32__const(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut results, 7)),
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_72, Message);
                    rt::temp!(t_74, AssertHelper);
                    Message::ctor(t_72.p());
                    let a_73 = t_72.live() as *const Message;
                    AssertHelper::ctor(
                        t_74.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        316,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_74.live(), a_73);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_f64_f64(
                &raw mut gtest_ar,
                c"a3 + 1".as_ptr(),
                c"results[8].f64()".as_ptr(),
                &(a3 + 1.0),
                &Val::f64__const(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut results, 8)),
            );
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_75, Message);
                    rt::temp!(t_77, AssertHelper);
                    Message::ctor(t_75.p());
                    let a_76 = t_75.live() as *const Message;
                    AssertHelper::ctor(
                        t_77.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        317,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_77.live(), a_76);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"a0 + 1".as_ptr(),
                c"results[9].i32()".as_ptr(),
                &a0.wrapping_add(1),
                &Val::i32__const(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut results, 9)),
            );
            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_78, Message);
                    rt::temp!(t_80, AssertHelper);
                    Message::ctor(t_78.p());
                    let a_79 = t_78.live() as *const Message;
                    AssertHelper::ctor(
                        t_80.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        318,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_80.live(), a_79);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare(
                &raw mut gtest_ar,
                c"a1 + 1".as_ptr(),
                c"results[10].i64()".as_ptr(),
                a1.wrapping_add(1),
                Val::i64_(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut results, 10)),
            );
            let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_81, Message);
                    rt::temp!(t_83, AssertHelper);
                    Message::ctor(t_81.p());
                    let a_82 = t_81.live() as *const Message;
                    AssertHelper::ctor(
                        t_83.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        319,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_83.live(), a_82);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_f32_f32(
                &raw mut gtest_ar,
                c"a2 + 1".as_ptr(),
                c"results[11].f32()".as_ptr(),
                &(a2 + 1.0),
                &Val::f32__const(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut results, 11)),
            );
            let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_84, Message);
                    rt::temp!(t_86, AssertHelper);
                    Message::ctor(t_84.p());
                    let a_85 = t_84.live() as *const Message;
                    AssertHelper::ctor(
                        t_86.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        320,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_86.live(), a_85);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_f64_f64(
                &raw mut gtest_ar,
                c"a3 + 1".as_ptr(),
                c"results[12].f64()".as_ptr(),
                &(a3 + 1.0),
                &Val::f64__const(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut results, 12)),
            );
            let _gtest_ar_13 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_87, Message);
                    rt::temp!(t_89, AssertHelper);
                    Message::ctor(t_87.p());
                    let a_88 = t_87.live() as *const Message;
                    AssertHelper::ctor(
                        t_89.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        321,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_89.live(), a_88);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"a0 + 1".as_ptr(),
                c"results[13].i32()".as_ptr(),
                &a0.wrapping_add(1),
                &Val::i32__const(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut results, 13)),
            );
            let _gtest_ar_14 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_90, Message);
                    rt::temp!(t_92, AssertHelper);
                    Message::ctor(t_90.p());
                    let a_91 = t_90.live() as *const Message;
                    AssertHelper::ctor(
                        t_92.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        322,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_92.live(), a_91);
                }
            }
        }
        // Test that {func} can be called after import/export round-tripping.
        __Cr_unique_ptr_3dab3::<Trap, destroyer>::op_assign_unique_ptr_Trap_destroyer_ref(
            &raw mut trap,
            &mut rt::scoped(Func::call(
                WasmCapiTest::GetExportedFunction(this as *mut WasmCapiTest, 0),
                &raw const args,
                &raw mut results,
            ))
            .0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1415_017fb::<Trap>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"trap".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const trap,
            );
            let _gtest_ar_15 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_93, Message);
                    rt::temp!(t_95, AssertHelper);
                    Message::ctor(t_93.p());
                    let a_94 = t_93.live() as *const Message;
                    AssertHelper::ctor(
                        t_95.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        326,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_95.live(), a_94);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"a0 + 1".as_ptr(),
                c"results[0].i32()".as_ptr(),
                &a0.wrapping_add(1),
                &Val::i32__const(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut results, 0)),
            );
            let _gtest_ar_16 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_96, Message);
                    rt::temp!(t_98, AssertHelper);
                    Message::ctor(t_96.p());
                    let a_97 = t_96.live() as *const Message;
                    AssertHelper::ctor(
                        t_98.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        327,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_98.live(), a_97);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare(
                &raw mut gtest_ar,
                c"a1 + 1".as_ptr(),
                c"results[1].i64()".as_ptr(),
                a1.wrapping_add(1),
                Val::i64_(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut results, 1)),
            );
            let _gtest_ar_17 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_99, Message);
                    rt::temp!(t_101, AssertHelper);
                    Message::ctor(t_99.p());
                    let a_100 = t_99.live() as *const Message;
                    AssertHelper::ctor(
                        t_101.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        328,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_101.live(), a_100);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_f32_f32(
                &raw mut gtest_ar,
                c"a2 + 1".as_ptr(),
                c"results[2].f32()".as_ptr(),
                &(a2 + 1.0),
                &Val::f32__const(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut results, 2)),
            );
            let _gtest_ar_18 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_102, Message);
                    rt::temp!(t_104, AssertHelper);
                    Message::ctor(t_102.p());
                    let a_103 = t_102.live() as *const Message;
                    AssertHelper::ctor(
                        t_104.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        329,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_104.live(), a_103);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_f64_f64(
                &raw mut gtest_ar,
                c"a3 + 1".as_ptr(),
                c"results[3].f64()".as_ptr(),
                &(a3 + 1.0),
                &Val::f64__const(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut results, 3)),
            );
            let _gtest_ar_19 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_105, Message);
                    rt::temp!(t_107, AssertHelper);
                    Message::ctor(t_105.p());
                    let a_106 = t_105.live() as *const Message;
                    AssertHelper::ctor(
                        t_107.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        330,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_107.live(), a_106);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Ref::same(
                    func.op_arrow() as *const Ref,
                    Val::ref_(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut results, 4)),
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_108, Message);
                    rt::temp!(t_111, basic_string<i8>);
                    rt::temp!(t_110, AssertHelper);
                    Message::ctor(t_108.p());
                    let a_109 = t_108.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_110.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                            __size_: 38,
                            _of: std::marker::PhantomData,
                        },
                        331,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_111.p(),
                                &raw const gtest_are_.assertion_result,
                                c"func->same(results[4].ref())".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_111.live()
                        }),
                    );
                    AssertHelper::op_assign(t_110.live(), a_109);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"a0 + 1".as_ptr(),
                c"results[5].i32()".as_ptr(),
                &a0.wrapping_add(1),
                &Val::i32__const(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut results, 5)),
            );
            let _gtest_ar_20 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_112, Message);
                    rt::temp!(t_114, AssertHelper);
                    Message::ctor(t_112.p());
                    let a_113 = t_112.live() as *const Message;
                    AssertHelper::ctor(
                        t_114.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        332,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_114.live(), a_113);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare(
                &raw mut gtest_ar,
                c"a1 + 1".as_ptr(),
                c"results[6].i64()".as_ptr(),
                a1.wrapping_add(1),
                Val::i64_(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut results, 6)),
            );
            let _gtest_ar_21 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_115, Message);
                    rt::temp!(t_117, AssertHelper);
                    Message::ctor(t_115.p());
                    let a_116 = t_115.live() as *const Message;
                    AssertHelper::ctor(
                        t_117.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        333,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_117.live(), a_116);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_f32_f32(
                &raw mut gtest_ar,
                c"a2 + 1".as_ptr(),
                c"results[7].f32()".as_ptr(),
                &(a2 + 1.0),
                &Val::f32__const(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut results, 7)),
            );
            let _gtest_ar_22 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_118, Message);
                    rt::temp!(t_120, AssertHelper);
                    Message::ctor(t_118.p());
                    let a_119 = t_118.live() as *const Message;
                    AssertHelper::ctor(
                        t_120.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        334,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_120.live(), a_119);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_f64_f64(
                &raw mut gtest_ar,
                c"a3 + 1".as_ptr(),
                c"results[8].f64()".as_ptr(),
                &(a3 + 1.0),
                &Val::f64__const(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut results, 8)),
            );
            let _gtest_ar_23 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_121, Message);
                    rt::temp!(t_123, AssertHelper);
                    Message::ctor(t_121.p());
                    let a_122 = t_121.live() as *const Message;
                    AssertHelper::ctor(
                        t_123.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        335,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_123.live(), a_122);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"a0 + 1".as_ptr(),
                c"results[9].i32()".as_ptr(),
                &a0.wrapping_add(1),
                &Val::i32__const(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut results, 9)),
            );
            let _gtest_ar_24 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_124, Message);
                    rt::temp!(t_126, AssertHelper);
                    Message::ctor(t_124.p());
                    let a_125 = t_124.live() as *const Message;
                    AssertHelper::ctor(
                        t_126.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        336,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_126.live(), a_125);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare(
                &raw mut gtest_ar,
                c"a1 + 1".as_ptr(),
                c"results[10].i64()".as_ptr(),
                a1.wrapping_add(1),
                Val::i64_(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut results, 10)),
            );
            let _gtest_ar_25 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_127, Message);
                    rt::temp!(t_129, AssertHelper);
                    Message::ctor(t_127.p());
                    let a_128 = t_127.live() as *const Message;
                    AssertHelper::ctor(
                        t_129.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        337,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_129.live(), a_128);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_f32_f32(
                &raw mut gtest_ar,
                c"a2 + 1".as_ptr(),
                c"results[11].f32()".as_ptr(),
                &(a2 + 1.0),
                &Val::f32__const(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut results, 11)),
            );
            let _gtest_ar_26 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_130, Message);
                    rt::temp!(t_132, AssertHelper);
                    Message::ctor(t_130.p());
                    let a_131 = t_130.live() as *const Message;
                    AssertHelper::ctor(
                        t_132.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        338,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_132.live(), a_131);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_f64_f64(
                &raw mut gtest_ar,
                c"a3 + 1".as_ptr(),
                c"results[12].f64()".as_ptr(),
                &(a3 + 1.0),
                &Val::f64__const(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut results, 12)),
            );
            let _gtest_ar_27 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_133, Message);
                    rt::temp!(t_135, AssertHelper);
                    Message::ctor(t_133.p());
                    let a_134 = t_133.live() as *const Message;
                    AssertHelper::ctor(
                        t_135.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        339,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_135.live(), a_134);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"a0 + 1".as_ptr(),
                c"results[13].i32()".as_ptr(),
                &a0.wrapping_add(1),
                &Val::i32__const(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut results, 13)),
            );
            let _gtest_ar_28 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_136, Message);
                    rt::temp!(t_138, AssertHelper);
                    Message::ctor(t_136.p());
                    let a_137 = t_136.live() as *const Message;
                    AssertHelper::ctor(
                        t_138.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        340,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_138.live(), a_137);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmCapiTest::ctor(this as *mut WasmCapiTest);
        (*this).base.base.vptr =
            &raw const WasmCapiTest_DirectCallCapiFunctionWithManyArgs_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmCapiTest_DirectCallCapiFunctionWithManyArgs_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmCapiTest_DirectCallCapiFunctionWithManyArgs_Test_test_info_() {
    *WasmCapiTest_DirectCallCapiFunctionWithManyArgs_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_a298_0a298);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmCapiTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DirectCallCapiFunctionWithManyArgs".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    252,
                );
                t_2.live()
            },
            GetTypeId_WasmCapiTest(),
            SuiteApiResolver::<WasmCapiTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                252,
            ),
            SuiteApiResolver::<WasmCapiTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                252,
            ),
            __Cr_unique_ptr_a298_0a298::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmCapiTest_DirectCallCapiFunctionWithManyArgs_Test>>(
                    TestFactoryImpl::<WasmCapiTest_DirectCallCapiFunctionWithManyArgs_Test>::internal_new_8ee8b(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmCapiTest_DirectCallCapiFunctionWithManyArgs_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmCapiTest::dtor(this as *mut WasmCapiTest); }
}

pub unsafe fn EchoAndCheckFuncRef(
    args: *const vec<Val>,
    results: *mut vec<Val>,
) -> __Cr_unique_ptr_3dab3<Trap, destroyer> {
    {
        rt::temp!(t_1, Val);
        Val::i32_(
            t_1.p(),
            if Val::ref_(vec::<Val>::wasm_op_index_usize_const_964e9(args, 0)).is_null() { 1 } else { 0 },
        );
        let a_2 = t_1.live();
        Val::op_assign(vec::<Val>::wasm_op_index_usize_9cb95(results, 0), a_2);
    }
    {
        rt::temp!(t_3, Val);
        Val::copy(t_3.p(), vec::<Val>::wasm_op_index_usize_const_964e9(args, 0));
        let a_4 = t_3.live();
        Val::op_assign(vec::<Val>::wasm_op_index_usize_9cb95(results, 1), a_4);
    }
    __Cr_unique_ptr_3dab3::<Trap, destroyer>::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
}

pub unsafe fn EchoTwoRefs(args: *const vec<Val>, results: *mut vec<Val>) -> __Cr_unique_ptr_3dab3<Trap, destroyer> {
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_080c5::<Ref>(
            &raw mut gtest_ar,
            c"nullptr".as_ptr(),
            c"args[0].ref()".as_ptr(),
            &std::ptr::null_mut::<rt::c_void>(),
            &Val::ref_(vec::<Val>::wasm_op_index_usize_const_964e9(args, 0)),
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
                    c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                    352,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_3.live(), a_2);
            }
        }
    }
    {
        rt::temp!(t_4, Val);
        Val::copy(t_4.p(), vec::<Val>::wasm_op_index_usize_const_964e9(args, 0));
        let a_5 = t_4.live();
        Val::op_assign(vec::<Val>::wasm_op_index_usize_9cb95(results, 0), a_5);
    }
    {
        rt::temp!(t_6, Val);
        Val::copy(t_6.p(), vec::<Val>::wasm_op_index_usize_const_964e9(args, 1));
        let a_7 = t_6.live();
        Val::op_assign(vec::<Val>::wasm_op_index_usize_9cb95(results, 1), a_7);
    }
    __Cr_unique_ptr_3dab3::<Trap, destroyer>::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiTest_FuncRefCallbackAndReturn_Test {
    pub base: WasmCapiTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiTest_FuncRefCallbackAndReturn_Test_vtable {
    pub destroy: unsafe fn(*mut WasmCapiTest_FuncRefCallbackAndReturn_Test),
    pub delete: unsafe fn(*mut WasmCapiTest_FuncRefCallbackAndReturn_Test),
    pub SetUp: unsafe fn(*mut WasmCapiTest_FuncRefCallbackAndReturn_Test),
    pub TearDown: unsafe fn(*mut WasmCapiTest_FuncRefCallbackAndReturn_Test),
    pub TestBody: unsafe fn(*mut WasmCapiTest_FuncRefCallbackAndReturn_Test),
    pub Setup: unsafe fn(*mut WasmCapiTest_FuncRefCallbackAndReturn_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmCapiTest_FuncRefCallbackAndReturn_Test_VTABLE: rt::Const<(
    rt::VTable<WasmCapiTest_FuncRefCallbackAndReturn_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmCapiTest_FuncRefCallbackAndReturn_Test_vtable {
        destroy: WasmCapiTest_FuncRefCallbackAndReturn_Test::dtor,
        delete: |p0| unsafe {
            WasmCapiTest_FuncRefCallbackAndReturn_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmCapiTest_FuncRefCallbackAndReturn_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmCapiTest_FuncRefCallbackAndReturn_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut cb_cpp_sig: __Cr_unique_ptr_3dab3<FuncType, destroyer> = {
            rt::temp!(t_3, __Cr_unique_ptr_3dab3<ValType, destroyer>);
            rt::temp!(t_1, vec_unique_ptr_ValType_destroyer);
            rt::temp!(t_4, __Cr_unique_ptr_3dab3<ValType, destroyer>);
            rt::temp!(t_5, __Cr_unique_ptr_3dab3<ValType, destroyer>);
            rt::temp!(t_2, vec_unique_ptr_ValType_destroyer);
            vec_unique_ptr_ValType_destroyer::make_unique_ptr_ValType_destroyer(t_1.p(), {
                *t_3.p() = ValType::make(val_kind::FUNCREF);
                t_3.live()
            });
            FuncType::make(t_1.live(), {
                vec_unique_ptr_ValType_destroyer::make_d46a(
                    t_2.p(),
                    {
                        *t_4.p() = ValType::make(val_kind::I32);
                        t_4.live()
                    },
                    {
                        *t_5.p() = ValType::make(val_kind::FUNCREF);
                        t_5.live()
                    },
                );
                t_2.live()
            })
        };
        let _cb_cpp_sig = rt::guard(&raw mut cb_cpp_sig);
        let mut cb =
            Func::make(WasmCapiTest::store(this as *mut WasmCapiTest), cb_cpp_sig.get(), Some(EchoAndCheckFuncRef));
        let _cb = rt::guard(&raw mut cb);
        let mut cb_two_refs_cpp_sig: __Cr_unique_ptr_3dab3<FuncType, destroyer> = {
            rt::temp!(t_8, __Cr_unique_ptr_3dab3<ValType, destroyer>);
            rt::temp!(t_9, __Cr_unique_ptr_3dab3<ValType, destroyer>);
            rt::temp!(t_6, vec_unique_ptr_ValType_destroyer);
            rt::temp!(t_10, __Cr_unique_ptr_3dab3<ValType, destroyer>);
            rt::temp!(t_11, __Cr_unique_ptr_3dab3<ValType, destroyer>);
            rt::temp!(t_7, vec_unique_ptr_ValType_destroyer);
            vec_unique_ptr_ValType_destroyer::make_d46a(
                t_6.p(),
                {
                    *t_8.p() = ValType::make(val_kind::FUNCREF);
                    t_8.live()
                },
                {
                    *t_9.p() = ValType::make(val_kind::EXTERNREF);
                    t_9.live()
                },
            );
            FuncType::make(t_6.live(), {
                vec_unique_ptr_ValType_destroyer::make_d46a(
                    t_7.p(),
                    {
                        *t_10.p() = ValType::make(val_kind::FUNCREF);
                        t_10.live()
                    },
                    {
                        *t_11.p() = ValType::make(val_kind::EXTERNREF);
                        t_11.live()
                    },
                );
                t_7.live()
            })
        };
        let _cb_two_refs_cpp_sig = rt::guard(&raw mut cb_two_refs_cpp_sig);
        let mut cb_two_refs =
            Func::make(WasmCapiTest::store(this as *mut WasmCapiTest), cb_two_refs_cpp_sig.get(), Some(EchoTwoRefs));
        let _cb_two_refs = rt::guard(&raw mut cb_two_refs);
        let mut cb_wasm_types: [ValueType; 3] =
            [kWasmI32.to_ValueType(), kWasmFuncRef.base.to_ValueType(), kWasmFuncRef.base.to_ValueType()];
        let mut cb_wasm_sig = Signature::<ValueType>::new(2, 1, &raw mut cb_wasm_types as *const ValueType);
        let cb_index = WasmModuleBuilder::AddImport_FunctionSig_ptr(
            WasmCapiTest::builder(this as *mut WasmCapiTest),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"cb".as_ptr(),
                __size_: 2,
                _of: std::marker::PhantomData,
            },
            &raw const cb_wasm_sig,
            basic_string_view::<i8, char_traits_i8>::new(),
            false,
            wasm_module_builder_import_encoding::kRegular,
        );
        let mut cb_two_refs_wasm_types: [ValueType; 4] = [
            kWasmFuncRef.base.to_ValueType(),
            kWasmExternRef.base.to_ValueType(),
            kWasmFuncRef.base.to_ValueType(),
            kWasmExternRef.base.to_ValueType(),
        ];
        let mut cb_two_refs_wasm_sig =
            Signature::<ValueType>::new(2, 2, &raw mut cb_two_refs_wasm_types as *const ValueType);
        let cb_two_refs_index = WasmModuleBuilder::AddImport_FunctionSig_ptr(
            WasmCapiTest::builder(this as *mut WasmCapiTest),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"cb_two_refs".as_ptr(),
                __size_: 11,
                _of: std::marker::PhantomData,
            },
            &raw const cb_two_refs_wasm_sig,
            basic_string_view::<i8, char_traits_i8>::new(),
            false,
            wasm_module_builder_import_encoding::kRegular,
        );
        let mut roundtrip_code: [u8; 4] = [kExprLocalGet as u8, 0, kExprCallFunction as u8, cb_index as u8];
        WasmCapiTest::AddExportedFunction(
            this as *mut WasmCapiTest,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"roundtrip".as_ptr(),
                __size_: 9,
                _of: std::marker::PhantomData,
            },
            &raw mut roundtrip_code as *mut u8,
            size_of::<[u8; 4]>(),
            &raw mut cb_wasm_sig,
        );
        let mut call_cb_null_code: [u8; 5] = [
            kExprRefNull as u8,
            ToByte_ValueTypeCode(kFuncRefCode),
            kExprCallFunction as u8,
            cb_index as u8,
            kExprDrop as u8,
        ];
        let mut i32_ret: [ValueType; 1] = [kWasmI32.to_ValueType()];
        let mut sig_i_v = Signature::<ValueType>::new(1, 0, &raw mut i32_ret as *const ValueType);
        WasmCapiTest::AddExportedFunction(
            this as *mut WasmCapiTest,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"call_cb_null".as_ptr(),
                __size_: 12,
                _of: std::marker::PhantomData,
            },
            &raw mut call_cb_null_code as *mut u8,
            size_of::<[u8; 5]>(),
            &raw mut sig_i_v,
        );
        // Declare function 3 (call_cb_null) in a global so WASM_REF_FUNC(3) is valid.
        WasmModuleBuilder::AddGlobal(
            WasmCapiTest::builder(this as *mut WasmCapiTest),
            kWasmFuncRef.base.to_ValueType(),
            false,
            WasmInitExpr::RefFuncConst(3),
        );
        let mut call_cb_nonnull_code: [u8; 5] =
            [kExprRefFunc as u8, 3, kExprCallFunction as u8, cb_index as u8, kExprDrop as u8];
        WasmCapiTest::AddExportedFunction(
            this as *mut WasmCapiTest,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"call_cb_nonnull".as_ptr(),
                __size_: 15,
                _of: std::marker::PhantomData,
            },
            &raw mut call_cb_nonnull_code as *mut u8,
            size_of::<[u8; 5]>(),
            &raw mut sig_i_v,
        );
        let mut funcref_ret: [ValueType; 1] = [kWasmFuncRef.base.to_ValueType()];
        let mut sig_r_v = Signature::<ValueType>::new(1, 0, &raw mut funcref_ret as *const ValueType);
        let mut ret_null_code: [u8; 2] = [kExprRefNull as u8, ToByte_ValueTypeCode(kFuncRefCode)];
        WasmCapiTest::AddExportedFunction(
            this as *mut WasmCapiTest,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"ret_null".as_ptr(),
                __size_: 8,
                _of: std::marker::PhantomData,
            },
            &raw mut ret_null_code as *mut u8,
            size_of::<[u8; 2]>(),
            &raw mut sig_r_v,
        );
        let mut ret_nonnull_code: [u8; 2] = [kExprRefFunc as u8, 3];
        WasmCapiTest::AddExportedFunction(
            this as *mut WasmCapiTest,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"ret_nonnull".as_ptr(),
                __size_: 11,
                _of: std::marker::PhantomData,
            },
            &raw mut ret_nonnull_code as *mut u8,
            size_of::<[u8; 2]>(),
            &raw mut sig_r_v,
        );
        // Unexported functions (indices 7 and 8) have no cached external JSFunction
        // until V8RefValueToWasm calls WasmInternalFunction::GetOrCreateExternal.
        let mut unexported_1_code: [u8; 2] = [kExprI32Const as u8, (11i32 & ((1 << 7) - 1)) as u8];
        WasmCapiTest::AddFunction(
            this as *mut WasmCapiTest,
            &raw mut unexported_1_code as *mut u8,
            size_of::<[u8; 2]>(),
            &raw mut sig_i_v,
        );
        WasmModuleBuilder::AddGlobal(
            WasmCapiTest::builder(this as *mut WasmCapiTest),
            kWasmFuncRef.base.to_ValueType(),
            false,
            WasmInitExpr::RefFuncConst(7),
        );
        let mut unexported_2_code: [u8; 2] = [kExprI32Const as u8, (22i32 & ((1 << 7) - 1)) as u8];
        WasmCapiTest::AddFunction(
            this as *mut WasmCapiTest,
            &raw mut unexported_2_code as *mut u8,
            size_of::<[u8; 2]>(),
            &raw mut sig_i_v,
        );
        WasmModuleBuilder::AddGlobal(
            WasmCapiTest::builder(this as *mut WasmCapiTest),
            kWasmFuncRef.base.to_ValueType(),
            false,
            WasmInitExpr::RefFuncConst(8),
        );
        let mut ret_two_refs_code: [u8; 4] = [kExprRefFunc as u8, 7, kExprLocalGet as u8, 1];
        WasmCapiTest::AddExportedFunction(
            this as *mut WasmCapiTest,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"ret_two_refs".as_ptr(),
                __size_: 12,
                _of: std::marker::PhantomData,
            },
            &raw mut ret_two_refs_code as *mut u8,
            size_of::<[u8; 4]>(),
            &raw mut cb_two_refs_wasm_sig,
        );
        let mut two_refs_ret_one_param_types: [ValueType; 3] =
            [kWasmFuncRef.base.to_ValueType(), kWasmExternRef.base.to_ValueType(), kWasmExternRef.base.to_ValueType()];
        let mut sig_rr_r = Signature::<ValueType>::new(2, 1, &raw mut two_refs_ret_one_param_types as *const ValueType);
        let mut call_cb_two_refs_code: [u8; 6] =
            [kExprRefFunc as u8, 8, kExprLocalGet as u8, 0, kExprCallFunction as u8, cb_two_refs_index as u8];
        WasmCapiTest::AddExportedFunction(
            this as *mut WasmCapiTest,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"call_cb_two_refs".as_ptr(),
                __size_: 16,
                _of: std::marker::PhantomData,
            },
            &raw mut call_cb_two_refs_code as *mut u8,
            size_of::<[u8; 6]>(),
            &raw mut sig_rr_r,
        );
        let mut imports = rt::room!(vec<*mut Extern>);
        vec::<*mut Extern>::make_T::<Func>(&raw mut imports, cb.get(), cb_two_refs.get());
        let _imports = rt::guard(&raw mut imports);
        WasmCapiTest::Instantiate(this as *mut WasmCapiTest, &raw mut imports);
        let roundtrip = WasmCapiTest::GetExportedFunction(this as *mut WasmCapiTest, 0);
        let call_cb_null = WasmCapiTest::GetExportedFunction(this as *mut WasmCapiTest, 1);
        let call_cb_nonnull = WasmCapiTest::GetExportedFunction(this as *mut WasmCapiTest, 2);
        let ret_null = WasmCapiTest::GetExportedFunction(this as *mut WasmCapiTest, 3);
        let ret_nonnull = WasmCapiTest::GetExportedFunction(this as *mut WasmCapiTest, 4);
        let ret_two_refs = WasmCapiTest::GetExportedFunction(this as *mut WasmCapiTest, 5);
        let call_cb_two_refs = WasmCapiTest::GetExportedFunction(this as *mut WasmCapiTest, 6);
        // Test PushArgs + v8_callback params/results + PopArgs with null and non-null
        // funcref.
        let mut rt_null_args = rt::room!(vec<Val>);
        {
            rt::temp!(t_13, __Cr_unique_ptr_3dab3<Ref, destroyer>);
            rt::temp!(t_12, Val);
            Val::ref__unique_ptr_Ref_destroyer_ref(t_12.p(), {
                *t_13.p() = __Cr_unique_ptr_3dab3::<Ref, destroyer>::new_157();
                t_13.live()
            });
            vec::<Val>::make_Val(&raw mut rt_null_args, t_12.live());
        }
        let _rt_null_args = rt::guard(&raw mut rt_null_args);
        let mut rt_results = rt::room!(vec<Val>);
        vec::<Val>::wasm_make_uninitialized_usize_b94ff(&raw mut rt_results, 2);
        let _rt_results = rt::guard(&raw mut rt_results);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1415_017fb::<Trap>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"roundtrip->call(rt_null_args, rt_results)".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &rt::scoped(Func::call(roundtrip, &raw const rt_null_args, &raw mut rt_results)).0,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor(
                        t_16.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        451,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"rt_results[0].i32()".as_ptr(),
                &1,
                &Val::i32__const(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut rt_results, 0)),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        452,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_T_1434_1dfdb::<Ref>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"rt_results[1].ref()".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                Val::ref_(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut rt_results, 1)),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_20, Message);
                    rt::temp!(t_22, AssertHelper);
                    Message::ctor(t_20.p());
                    let a_21 = t_20.live() as *const Message;
                    AssertHelper::ctor(
                        t_22.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        453,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_22.live(), a_21);
                }
            }
        }
        let mut rt_func_args = rt::room!(vec<Val>);
        {
            rt::temp!(t_24, __Cr_unique_ptr_3dab3<Func, destroyer>);
            rt::temp!(t_25, __Cr_unique_ptr_3dab3<Ref, destroyer>);
            rt::temp!(t_23, Val);
            Val::ref__unique_ptr_Ref_destroyer_ref(t_23.p(), {
                *t_24.p() = Func::copy(call_cb_null);
                *t_25.p() = __Cr_unique_ptr_3dab3::<Ref, destroyer>::__Cr_new_T_192_d4ff1::<Func>(t_24.live());
                t_25.live()
            });
            vec::<Val>::make_Val(&raw mut rt_func_args, t_23.live());
        }
        let _rt_func_args = rt::guard(&raw mut rt_func_args);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1415_017fb::<Trap>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"roundtrip->call(rt_func_args, rt_results)".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &rt::scoped(Func::call(roundtrip, &raw const rt_func_args, &raw mut rt_results)).0,
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_26, Message);
                    rt::temp!(t_28, AssertHelper);
                    Message::ctor(t_26.p());
                    let a_27 = t_26.live() as *const Message;
                    AssertHelper::ctor(
                        t_28.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        456,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_28.live(), a_27);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"rt_results[0].i32()".as_ptr(),
                &0,
                &Val::i32__const(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut rt_results, 0)),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_29, Message);
                    rt::temp!(t_31, AssertHelper);
                    Message::ctor(t_29.p());
                    let a_30 = t_29.live() as *const Message;
                    AssertHelper::ctor(
                        t_31.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        457,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_31.live(), a_30);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_080c5::<Ref>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"rt_results[1].ref()".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &Val::ref_(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut rt_results, 1)),
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_32, Message);
                    rt::temp!(t_34, AssertHelper);
                    Message::ctor(t_32.p());
                    let a_33 = t_32.live() as *const Message;
                    AssertHelper::ctor(
                        t_34.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        458,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_34.live(), a_33);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Ref::same(
                    call_cb_null as *const Ref,
                    Val::ref_(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut rt_results, 1)),
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_35, Message);
                    rt::temp!(t_38, basic_string<i8>);
                    rt::temp!(t_37, AssertHelper);
                    Message::ctor(t_35.p());
                    let a_36 = t_35.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_37.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                            __size_: 38,
                            _of: std::marker::PhantomData,
                        },
                        459,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_38.p(),
                                &raw const gtest_are_.assertion_result,
                                c"call_cb_null->same(rt_results[1].ref())".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_38.live()
                        }),
                    );
                    AssertHelper::op_assign(t_37.live(), a_36);
                }
            }
        }
        let mut empty_args = rt::room!(vec<Val>);
        vec::<Val>::wasm_make_48fcd(&raw mut empty_args);
        let _empty_args = rt::guard(&raw mut empty_args);
        let mut results = rt::room!(vec<Val>);
        vec::<Val>::wasm_make_uninitialized_usize_b94ff(&raw mut results, 1);
        let _results = rt::guard(&raw mut results);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1415_017fb::<Trap>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"call_cb_null->call(empty_args, results)".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &rt::scoped(Func::call(call_cb_null, &raw const empty_args, &raw mut results)).0,
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_39, Message);
                    rt::temp!(t_41, AssertHelper);
                    Message::ctor(t_39.p());
                    let a_40 = t_39.live() as *const Message;
                    AssertHelper::ctor(
                        t_41.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        464,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_41.live(), a_40);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"results[0].i32()".as_ptr(),
                &1,
                &Val::i32__const(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut results, 0)),
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_42, Message);
                    rt::temp!(t_44, AssertHelper);
                    Message::ctor(t_42.p());
                    let a_43 = t_42.live() as *const Message;
                    AssertHelper::ctor(
                        t_44.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        465,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_44.live(), a_43);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1415_017fb::<Trap>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"call_cb_nonnull->call(empty_args, results)".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &rt::scoped(Func::call(call_cb_nonnull, &raw const empty_args, &raw mut results)).0,
            );
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_45, Message);
                    rt::temp!(t_47, AssertHelper);
                    Message::ctor(t_45.p());
                    let a_46 = t_45.live() as *const Message;
                    AssertHelper::ctor(
                        t_47.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        467,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_47.live(), a_46);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"results[0].i32()".as_ptr(),
                &0,
                &Val::i32__const(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut results, 0)),
            );
            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_48, Message);
                    rt::temp!(t_50, AssertHelper);
                    Message::ctor(t_48.p());
                    let a_49 = t_48.live() as *const Message;
                    AssertHelper::ctor(
                        t_50.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        468,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_50.live(), a_49);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1415_017fb::<Trap>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"ret_null->call(empty_args, results)".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &rt::scoped(Func::call(ret_null, &raw const empty_args, &raw mut results)).0,
            );
            let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_51, Message);
                    rt::temp!(t_53, AssertHelper);
                    Message::ctor(t_51.p());
                    let a_52 = t_51.live() as *const Message;
                    AssertHelper::ctor(
                        t_53.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        470,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_53.live(), a_52);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_T_1434_1dfdb::<Ref>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"results[0].ref()".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                Val::ref_(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut results, 0)),
            );
            let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_54, Message);
                    rt::temp!(t_56, AssertHelper);
                    Message::ctor(t_54.p());
                    let a_55 = t_54.live() as *const Message;
                    AssertHelper::ctor(
                        t_56.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        471,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_56.live(), a_55);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1415_017fb::<Trap>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"ret_nonnull->call(empty_args, results)".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &rt::scoped(Func::call(ret_nonnull, &raw const empty_args, &raw mut results)).0,
            );
            let _gtest_ar_13 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_57, Message);
                    rt::temp!(t_59, AssertHelper);
                    Message::ctor(t_57.p());
                    let a_58 = t_57.live() as *const Message;
                    AssertHelper::ctor(
                        t_59.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        473,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_59.live(), a_58);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_080c5::<Ref>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"results[0].ref()".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &Val::ref_(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut results, 0)),
            );
            let _gtest_ar_14 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_60, Message);
                    rt::temp!(t_62, AssertHelper);
                    Message::ctor(t_60.p());
                    let a_61 = t_60.live() as *const Message;
                    AssertHelper::ctor(
                        t_62.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        474,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_62.live(), a_61);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Ref::same(
                    call_cb_null as *const Ref,
                    Val::ref_(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut results, 0)),
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_63, Message);
                    rt::temp!(t_66, basic_string<i8>);
                    rt::temp!(t_65, AssertHelper);
                    Message::ctor(t_63.p());
                    let a_64 = t_63.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_65.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                            __size_: 38,
                            _of: std::marker::PhantomData,
                        },
                        475,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_66.p(),
                                &raw const gtest_are_.assertion_result,
                                c"call_cb_null->same(results[0].ref())".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_66.live()
                        }),
                    );
                    AssertHelper::op_assign(t_65.live(), a_64);
                }
            }
        }
        // Verify GC safety when GetOrCreateExternal allocates for an unexported
        // funcref while a second reference slot is also being unpacked in PopArgs /
        // FuncData::v8_callback.
        {
            let isolate = StoreImpl::i_isolate(WasmCapiTest::store(this as *mut WasmCapiTest) as *const StoreImpl);
            let mut foreign1 = Foreign::make(WasmCapiTest::store(this as *mut WasmCapiTest));
            let _foreign1 = rt::guard(&raw mut foreign1);
            let mut args1 = rt::room!(vec<Val>);
            {
                rt::temp!(t_69, __Cr_unique_ptr_3dab3<Func, destroyer>);
                rt::temp!(t_70, __Cr_unique_ptr_3dab3<Ref, destroyer>);
                rt::temp!(t_67, Val);
                rt::temp!(t_71, __Cr_unique_ptr_3dab3<Foreign, destroyer>);
                rt::temp!(t_72, __Cr_unique_ptr_3dab3<Ref, destroyer>);
                rt::temp!(t_68, Val);
                Val::ref__unique_ptr_Ref_destroyer_ref(t_67.p(), {
                    *t_69.p() = Func::copy(call_cb_null);
                    *t_70.p() = __Cr_unique_ptr_3dab3::<Ref, destroyer>::__Cr_new_T_192_d4ff1::<Func>(t_69.live());
                    t_70.live()
                });
                vec::<Val>::make_Val_Val(&raw mut args1, t_67.live(), {
                    Val::ref__unique_ptr_Ref_destroyer_ref(t_68.p(), {
                        *t_71.p() = Foreign::copy(foreign1.op_arrow());
                        *t_72.p() =
                            __Cr_unique_ptr_3dab3::<Ref, destroyer>::__Cr_new_T_192_d4ff1::<Foreign>(t_71.live());
                        t_72.live()
                    });
                    t_68.live()
                });
            }
            let _args1 = rt::guard(&raw mut args1);
            let mut two_results = rt::room!(vec<Val>);
            vec::<Val>::wasm_make_uninitialized_usize_b94ff(&raw mut two_results, 2);
            let _two_results = rt::guard(&raw mut two_results);
            HeapAllocator::SetAllocationGcInterval(1);
            Heap::set_allocation_timeout(Isolate::heap(isolate), 1);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1415_017fb::<Trap>(
                    &raw mut gtest_ar,
                    c"nullptr".as_ptr(),
                    c"ret_two_refs->call(args1, two_results)".as_ptr(),
                    &std::ptr::null_mut::<rt::c_void>(),
                    &rt::scoped(Func::call(ret_two_refs, &raw const args1, &raw mut two_results)).0,
                );
                let _gtest_ar_15 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_73, Message);
                        rt::temp!(t_75, AssertHelper);
                        Message::ctor(t_73.p());
                        let a_74 = t_73.live() as *const Message;
                        AssertHelper::ctor(
                            t_75.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                            493,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_75.live(), a_74);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_080c5::<Ref>(
                    &raw mut gtest_ar,
                    c"nullptr".as_ptr(),
                    c"two_results[0].ref()".as_ptr(),
                    &std::ptr::null_mut::<rt::c_void>(),
                    &Val::ref_(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut two_results, 0)),
                );
                let _gtest_ar_16 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_76, Message);
                        rt::temp!(t_78, AssertHelper);
                        Message::ctor(t_76.p());
                        let a_77 = t_76.live() as *const Message;
                        AssertHelper::ctor(
                            t_78.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                            494,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_78.live(), a_77);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_080c5::<Ref>(
                    &raw mut gtest_ar,
                    c"nullptr".as_ptr(),
                    c"two_results[1].ref()".as_ptr(),
                    &std::ptr::null_mut::<rt::c_void>(),
                    &Val::ref_(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut two_results, 1)),
                );
                let _gtest_ar_17 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_79, Message);
                        rt::temp!(t_81, AssertHelper);
                        Message::ctor(t_79.p());
                        let a_80 = t_79.live() as *const Message;
                        AssertHelper::ctor(
                            t_81.p(),
                            TestPartResult::kFatalFailure,
                            c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                            495,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_81.live(), a_80);
                    }
                    return;
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(Ref::same(
                        foreign1.op_arrow() as *const Ref,
                        Val::ref_(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut two_results, 1)),
                    )),
                    expected_result: true,
                };
                let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_82, Message);
                        rt::temp!(t_85, basic_string<i8>);
                        rt::temp!(t_84, AssertHelper);
                        Message::ctor(t_82.p());
                        let a_83 = t_82.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_84.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                                __size_: 38,
                                _of: std::marker::PhantomData,
                            },
                            496,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_85.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"foreign1->same(two_results[1].ref())".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_85.live()
                            }),
                        );
                        AssertHelper::op_assign(t_84.live(), a_83);
                    }
                }
            }
            let mut foreign2 = Foreign::make(WasmCapiTest::store(this as *mut WasmCapiTest));
            let _foreign2 = rt::guard(&raw mut foreign2);
            let mut args2 = rt::room!(vec<Val>);
            {
                rt::temp!(t_87, __Cr_unique_ptr_3dab3<Foreign, destroyer>);
                rt::temp!(t_88, __Cr_unique_ptr_3dab3<Ref, destroyer>);
                rt::temp!(t_86, Val);
                Val::ref__unique_ptr_Ref_destroyer_ref(t_86.p(), {
                    *t_87.p() = Foreign::copy(foreign2.op_arrow());
                    *t_88.p() = __Cr_unique_ptr_3dab3::<Ref, destroyer>::__Cr_new_T_192_d4ff1::<Foreign>(t_87.live());
                    t_88.live()
                });
                vec::<Val>::make_Val(&raw mut args2, t_86.live());
            }
            let _args2 = rt::guard(&raw mut args2);
            Heap::set_allocation_timeout(Isolate::heap(isolate), 1);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1415_017fb::<Trap>(
                    &raw mut gtest_ar,
                    c"nullptr".as_ptr(),
                    c"call_cb_two_refs->call(args2, two_results)".as_ptr(),
                    &std::ptr::null_mut::<rt::c_void>(),
                    &rt::scoped(Func::call(call_cb_two_refs, &raw const args2, &raw mut two_results)).0,
                );
                let _gtest_ar_18 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_89, Message);
                        rt::temp!(t_91, AssertHelper);
                        Message::ctor(t_89.p());
                        let a_90 = t_89.live() as *const Message;
                        AssertHelper::ctor(
                            t_91.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                            503,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_91.live(), a_90);
                    }
                }
            }
            HeapAllocator::SetAllocationGcInterval(-1);
            Heap::set_allocation_timeout(Isolate::heap(isolate), 0);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_080c5::<Ref>(
                    &raw mut gtest_ar,
                    c"nullptr".as_ptr(),
                    c"two_results[0].ref()".as_ptr(),
                    &std::ptr::null_mut::<rt::c_void>(),
                    &Val::ref_(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut two_results, 0)),
                );
                let _gtest_ar_19 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_92, Message);
                        rt::temp!(t_94, AssertHelper);
                        Message::ctor(t_92.p());
                        let a_93 = t_92.live() as *const Message;
                        AssertHelper::ctor(
                            t_94.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                            508,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_94.live(), a_93);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_080c5::<Ref>(
                    &raw mut gtest_ar,
                    c"nullptr".as_ptr(),
                    c"two_results[1].ref()".as_ptr(),
                    &std::ptr::null_mut::<rt::c_void>(),
                    &Val::ref_(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut two_results, 1)),
                );
                let _gtest_ar_20 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_95, Message);
                        rt::temp!(t_97, AssertHelper);
                        Message::ctor(t_95.p());
                        let a_96 = t_95.live() as *const Message;
                        AssertHelper::ctor(
                            t_97.p(),
                            TestPartResult::kFatalFailure,
                            c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                            509,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_97.live(), a_96);
                    }
                    return;
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(Ref::same(
                        foreign2.op_arrow() as *const Ref,
                        Val::ref_(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut two_results, 1)),
                    )),
                    expected_result: true,
                };
                let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_98, Message);
                        rt::temp!(t_101, basic_string<i8>);
                        rt::temp!(t_100, AssertHelper);
                        Message::ctor(t_98.p());
                        let a_99 = t_98.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_100.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                                __size_: 38,
                                _of: std::marker::PhantomData,
                            },
                            510,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_101.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"foreign2->same(two_results[1].ref())".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_101.live()
                            }),
                        );
                        AssertHelper::op_assign(t_100.live(), a_99);
                    }
                }
            }
        }
        // Also test standalone mutable FUNCREF Global::make / get / set.
        let mut global_type = GlobalType::make(&mut rt::scoped(ValType::make(val_kind::FUNCREF)).0, mutability::VAR);
        let _global_type = rt::guard(&raw mut global_type);
        let mut global: __Cr_unique_ptr_3dab3<Global, destroyer> = {
            rt::temp!(t_103, __Cr_unique_ptr_3dab3<Ref, destroyer>);
            rt::temp!(t_102, Val);
            Global::make(WasmCapiTest::store(this as *mut WasmCapiTest), global_type.get(), {
                Val::ref__unique_ptr_Ref_destroyer_ref(t_102.p(), {
                    *t_103.p() = __Cr_unique_ptr_3dab3::<Ref, destroyer>::new_157();
                    t_103.live()
                });
                t_102.live()
            })
        };
        let _global = rt::guard(&raw mut global);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_104, Val);
                EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_T_1434_1dfdb::<Ref>(
                    &raw mut gtest_ar,
                    c"nullptr".as_ptr(),
                    c"global->get().ref()".as_ptr(),
                    std::ptr::null_mut::<rt::c_void>(),
                    Val::ref_({
                        Global::get(t_104.p(), global.op_arrow());
                        t_104.live()
                    }),
                );
            }
            let _gtest_ar_21 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_105, Message);
                    rt::temp!(t_107, AssertHelper);
                    Message::ctor(t_105.p());
                    let a_106 = t_105.live() as *const Message;
                    AssertHelper::ctor(
                        t_107.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        518,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_107.live(), a_106);
                }
            }
        }
        {
            rt::temp!(t_109, __Cr_unique_ptr_3dab3<Func, destroyer>);
            rt::temp!(t_110, __Cr_unique_ptr_3dab3<Ref, destroyer>);
            rt::temp!(t_108, Val);
            Global::set(global.op_arrow(), {
                Val::ref__unique_ptr_Ref_destroyer_ref(t_108.p(), {
                    *t_109.p() = Func::copy(call_cb_null);
                    *t_110.p() = __Cr_unique_ptr_3dab3::<Ref, destroyer>::__Cr_new_T_192_d4ff1::<Func>(t_109.live());
                    t_110.live()
                });
                t_108.live()
            });
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_111, Val);
                internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_080c5::<Ref>(
                    &raw mut gtest_ar,
                    c"nullptr".as_ptr(),
                    c"global->get().ref()".as_ptr(),
                    &std::ptr::null_mut::<rt::c_void>(),
                    &Val::ref_({
                        Global::get(t_111.p(), global.op_arrow());
                        t_111.live()
                    }),
                );
            }
            let _gtest_ar_22 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_112, Message);
                    rt::temp!(t_114, AssertHelper);
                    Message::ctor(t_112.p());
                    let a_113 = t_112.live() as *const Message;
                    AssertHelper::ctor(
                        t_114.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        520,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_114.live(), a_113);
                }
                return;
            }
        }
        {
            let mut gtest_are_: AssertionResultExpectation = {
                rt::temp!(t_115, Val);
                Global::get(t_115.p(), global.op_arrow());
                AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(Ref::same(
                        call_cb_null as *const Ref,
                        Val::ref_(t_115.live()),
                    )),
                    expected_result: true,
                }
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_116, Message);
                    rt::temp!(t_119, basic_string<i8>);
                    rt::temp!(t_118, AssertHelper);
                    Message::ctor(t_116.p());
                    let a_117 = t_116.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_118.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                            __size_: 38,
                            _of: std::marker::PhantomData,
                        },
                        521,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_119.p(),
                                &raw const gtest_are_.assertion_result,
                                c"call_cb_null->same(global->get().ref())".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_119.live()
                        }),
                    );
                    AssertHelper::op_assign(t_118.live(), a_117);
                }
            }
        }
        {
            rt::temp!(t_121, __Cr_unique_ptr_3dab3<Ref, destroyer>);
            rt::temp!(t_120, Val);
            Global::set(global.op_arrow(), {
                Val::ref__unique_ptr_Ref_destroyer_ref(t_120.p(), {
                    *t_121.p() = __Cr_unique_ptr_3dab3::<Ref, destroyer>::new_157();
                    t_121.live()
                });
                t_120.live()
            });
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_122, Val);
                EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_T_1434_1dfdb::<Ref>(
                    &raw mut gtest_ar,
                    c"nullptr".as_ptr(),
                    c"global->get().ref()".as_ptr(),
                    std::ptr::null_mut::<rt::c_void>(),
                    Val::ref_({
                        Global::get(t_122.p(), global.op_arrow());
                        t_122.live()
                    }),
                );
            }
            let _gtest_ar_23 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_123, Message);
                    rt::temp!(t_125, AssertHelper);
                    Message::ctor(t_123.p());
                    let a_124 = t_123.live() as *const Message;
                    AssertHelper::ctor(
                        t_125.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        523,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_125.live(), a_124);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmCapiTest::ctor(this as *mut WasmCapiTest);
        (*this).base.base.vptr =
            &raw const WasmCapiTest_FuncRefCallbackAndReturn_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmCapiTest_FuncRefCallbackAndReturn_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmCapiTest_FuncRefCallbackAndReturn_Test_test_info_() {
    *WasmCapiTest_FuncRefCallbackAndReturn_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8afd);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmCapiTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FuncRefCallbackAndReturn".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    360,
                );
                t_2.live()
            },
            GetTypeId_WasmCapiTest(),
            SuiteApiResolver::<WasmCapiTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                360,
            ),
            SuiteApiResolver::<WasmCapiTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                360,
            ),
            unique_ptr_8afd::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmCapiTest_FuncRefCallbackAndReturn_Test>>(
                    TestFactoryImpl::<WasmCapiTest_FuncRefCallbackAndReturn_Test>::internal_new_f242b946acde8c5d(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmCapiTest_FuncRefCallbackAndReturn_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmCapiTest::dtor(this as *mut WasmCapiTest); }
}
