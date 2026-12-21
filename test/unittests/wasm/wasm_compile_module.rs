// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/wasm-compile-module.h

use std::ptr;
use crate::include::libplatform::libplatform::MessageLoopBehavior;
use crate::include::v8_maybe::New;
use crate::include::v8_wasm::ModuleCachingInterface;
use crate::lib::atomic::{AtomicBaseFalse, AtomicBool, MEMORY_ORDER_RELAXED, __cxx_atomic_base_impl};
use crate::lib::functional::{__policy_storage, function};
use crate::lib::memory::{make_shared, shared_ptr};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::Vector;
use crate::src::common::globals::MAX_INT;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::init::v8::V8;
use crate::src::libplatform::default_platform::pump_message_loop;
use crate::src::objects::objects::print;
use crate::src::objects::union::JSAny;
use crate::src::wasm::streaming_decoder::StreamingDecoder;
use crate::src::wasm::wasm_engine::{CompilationResultResolver, get_wasm_engine};
use crate::src::wasm::wasm_features::{CompileTimeImports, WasmEnabledFeatures};
use crate::src::wasm::wasm_objects::WasmModuleObject;
use crate::src::wasm::wasm_result::ErrorThrower;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ge_usize_usize;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, assert_eq_2, assert_false, fail,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::src::gtest::get_bool_assertion_failure_message;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCompileHelper {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCompileHelperTestResolver {
    pub base: CompilationResultResolver,
    pub pending: AtomicBool,
}

rt::derives!(WasmCompileHelperTestResolver, base: CompilationResultResolver);

impl WasmCompileHelperTestResolver {
    #[inline]
    pub unsafe fn on_compilation_succeeded(&self, module: DirectHandle<WasmModuleObject>) {
        assert_false!(module.is_null(), c"../../test/unittests/wasm/wasm-compile-module.h", c"module.is_null()", 78);
        assert_eq_2!(
            Ptr::to(&mut true),
            Ptr::to(&mut AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::exchange(
                &self.pending,
                false,
                MEMORY_ORDER_RELAXED
            )),
            bool,
            bool,
            c"true",
            c"pending_.exchange(false, std::memory_order_relaxed)",
            c"../../test/unittests/wasm/wasm-compile-module.h",
            79
        );
    }

    #[inline]
    pub unsafe fn on_compilation_failed(&self, error_reason: DirectHandle<JSAny, Handle<JSAny>>) {
        print(error_reason.deref().base);
        fail!(c"../../test/unittests/wasm/wasm-compile-module.h", 84);
    }

    #[inline]
    pub unsafe fn pending(&self) -> bool {
        AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::load(&self.pending, MEMORY_ORDER_RELAXED)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCompileHelperTestResolverVtable {
    pub on_compilation_succeeded: unsafe fn(*mut WasmCompileHelperTestResolver, usize),
    pub on_compilation_failed: unsafe fn(*mut WasmCompileHelperTestResolver, usize),
    pub destroy: unsafe fn(*mut WasmCompileHelperTestResolver),
    pub delete: unsafe fn(*mut WasmCompileHelperTestResolver),
}

impl WasmCompileHelper {
    #[inline]
    pub unsafe fn sync_compile(isolate: Ptr<Isolate>, bytes: Ptr<UniqueArray<u8>>) {
        rt::scoped!(ErrorThrower, thrower = ErrorThrower::new(isolate, c"WasmCompileHelper::SyncCompile".p()));
        {
            rt::temp!(t, CompileTimeImports);
            rt::temp!(t_2, UniqueArray<u8>);
            get_wasm_engine().sync_compile(
                isolate,
                WasmEnabledFeatures::all(),
                {
                    *t.p().m() = CompileTimeImports::new();
                    t.live()
                },
                thrower.p(),
                {
                    t_2.p().construct(bytes);
                    t_2.live()
                },
                string_view::new(),
                MaybeDirectHandle::new(),
            );
        }
        rt::scoped!(
            AssertionResultExpectation,
            gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::from_bool(thrower.error()),
                expected_result: false
            }
        );
        if !gtest_are_.to_bool() {
            rt::object!(t = Message::construct());
            let a = t.shl_4(thrower.error_msg());
            let a_2 = string_view::of(c"../../test/unittests/wasm/wasm-compile-module.h");
            rt::object!(
                string,
                t_2 = get_bool_assertion_failure_message(
                    gtest_are_.assertion_result.p(),
                    c"thrower.error()".p(),
                    c"true".p(),
                    c"false".p()
                )
            );
            rt::object!(
                t_3 = AssertHelper::construct_string_view(
                    TestPartResultType::FatalFailure,
                    a_2,
                    29,
                    t_2.to_basic_string_view()
                )
            );
            t_3.assign(a);
        }
    }

    #[inline]
    pub unsafe fn async_compile(isolate: Ptr<Isolate>, bytes: Ptr<UniqueArray<u8>>) {
        rt::scoped!(
            shared_ptr<WasmCompileHelperTestResolver>,
            resolver = make_shared::<WasmCompileHelperTestResolver>()
        );
        {
            rt::temp!(t, CompileTimeImports);
            rt::temp!(t_2, UniqueArray<u8>);
            get_wasm_engine().async_compile(
                isolate,
                WasmEnabledFeatures::all(),
                {
                    *t.p().m() = CompileTimeImports::new();
                    t.live()
                },
                shared_ptr::from_shared_ptr_copy(resolver),
                {
                    t_2.p().construct(bytes);
                    t_2.live()
                },
                c"WasmCompileHelper::AsyncCompile".p(),
            );
        }
        while resolver.pending() {
            pump_message_loop(V8::get_current_platform(), isolate.cast(), MessageLoopBehavior::DoNotWait);
        }
    }

    #[inline]
    pub unsafe fn streaming_compile(isolate: Ptr<Isolate>, bytes: Vector<u8>) {
        rt::scoped!(
            shared_ptr<WasmCompileHelperTestResolver>,
            resolver = make_shared::<WasmCompileHelperTestResolver>()
        );
        rt::scoped!(
            shared_ptr<StreamingDecoder>,
            streaming_decoder = get_wasm_engine().start_streaming_compilation(
                WasmEnabledFeatures::all(),
                Ptr::to(&mut rt::scoped(CompileTimeImports::new()).0),
                c"StreamingCompile".p(),
                shared_ptr::from_shared_ptr_copy(resolver)
            )
        );
        streaming_decoder.initialize_isolate_specific_info(isolate);
        let rng = isolate.random_number_generator();
        let remaining_bytes = bytes;
        while !remaining_bytes.empty() {
            // Split randomly; with 10% probability do not split.
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_usize_usize(c"size_t{kMaxInt / 2}".p(), c"remaining_bytes.size()".p(), Ptr::to(&mut ((MAX_INT / 2) as usize)), Ptr::to(&mut remaining_bytes.size())));
                if !gtest_ar.to_bool() {
                    {
                        rt::object!(t = Message::construct());
                        rt::object!(
                            t_2 = AssertHelper::construct(
                                TestPartResultType::FatalFailure,
                                c"../../test/unittests/wasm/wasm-compile-module.h".p(),
                                56,
                                gtest_ar.failure_message()
                            )
                        );
                        t_2.assign(t);
                    }
                    return;
                }
            }
            let split_point: usize = if remaining_bytes.size() == 1 || rng.next_int_with_max(10) == 0 {
                remaining_bytes.size()
            } else {
                1i32.wrapping_add(rng.next_int_with_max(remaining_bytes.size().wrapping_sub(1) as i32)) as usize
            };
            streaming_decoder.on_bytes_received(remaining_bytes.sub_vector(0, split_point));
            remaining_bytes.add_assign(split_point);
        }
        streaming_decoder.finish(
            Ptr::to(&mut rt::scoped(function::<*const __policy_storage, *mut ModuleCachingInterface>::new()).0),
            false,
        );
        while resolver.pending() {
            pump_message_loop(V8::get_current_platform(), isolate.cast(), MessageLoopBehavior::DoNotWait);
        }
    }
}

impl WasmCompileHelperTestResolver {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: CompilationResultResolver::new(), pending: AtomicBool::from_value(true) };
        this.vptr = Ptr::new(rt::table!(WASM_COMPILE_HELPER_TEST_RESOLVER_VTABLE));
        this
    }

    #[inline(always)]
    pub unsafe fn dyn_destroy(&self) {
        ((*self.p().cast::<Ptr<WasmCompileHelperTestResolverVtable>>()).destroy)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) { CompilationResultResolver::destroy(self); }
}

pub static WASM_COMPILE_HELPER_TEST_RESOLVER_VTABLE: rt::Const<(rt::VTable<WasmCompileHelperTestResolverVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WasmCompileHelperTestResolverVtable {
            on_compilation_succeeded: |p0, p1| unsafe { (*p0).on_compilation_succeeded(rt::same_bytes(p1)) },
            on_compilation_failed: |p0, p1| unsafe { (*p0).on_compilation_failed(rt::same_bytes(p1)) },
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
        },
    },));

rt::forward!(WasmCompileHelperTestResolver as New: new() -> Self = Self::new);
