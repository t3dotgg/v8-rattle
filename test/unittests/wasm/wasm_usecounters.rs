// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/wasm-usecounters.cc

use std::marker::PhantomData;
use std::ptr;
use crate::include::v8_isolate::{Isolate, UseCounterFeature};
use crate::lib::initializer_list::initializer_list;
use crate::lib::map::MapI32UseCounterFeature;
use crate::lib::memory::allocator;
use crate::lib::string::string;
use crate::lib::utility::pair;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::base::unique_array::{UniqueArray, unique_copy_of_zone_buffer};
use crate::src::base::vector::Vector;
use crate::src::codegen::signature::FunctionSig;
use crate::src::handles::handles::HandleScope;
use crate::src::wasm::struct_types::{BuilderImpl, ComputeOffsets, StructType};
use crate::src::wasm::value_type::{Exactness, HeapType, NO_SUPER_TYPE, RefTypeKind, ValueType, WASM_ANY_REF, WASM_I32};
use crate::src::wasm::wasm_constants::FUNC_REF_CODE;
use crate::src::wasm::wasm_module_builder::{WasmModuleBuilder, ZoneBuffer};
use crate::src::wasm::wasm_opcodes::{
    EXPR_DROP, EXPR_END, EXPR_I32_CONST, EXPR_LOCAL_GET, EXPR_REF_NULL, EXPR_REF_TEST, EXPR_STRUCT_NEW, GC_PREFIX,
};
use crate::src::zone::zone::Zone;
use crate::test_::common::wasm::test_signatures::TestSignatures;
use crate::test_::common::wasm::wasm_macro_gen::to_byte;
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    UnorderedElementsAreArrayMatcher, unordered_elements_are_array,
};
use crate::test_::unittests::test_utils::{
    WithContextMixin, WithInternalIsolateMixin, WithIsolateScopeMixinCompileType, WithZoneMixin,
};
use crate::test_::unittests::wasm::wasm_compile_module::WasmCompileHelper;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    PredicateFormatterFromMatcher, make_predicate_formatter_from_matcher_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestSetupShouldBeSpelledSetUp, UnitTest, WithParamInterface, WithParamInterfaceVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_param_test::values_with_3_args;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, always_false,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::{
    ParamGenerator, TestMetaFactory, TestParamInfo,
};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

impl CompileType {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::Streaming as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CompileType {
    Sync,
    Async,
    Streaming,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmUseCounterTest {
    pub base: WithZoneMixin<WithInternalIsolateMixin<WithContextMixin<WithIsolateScopeMixinCompileType>>>,
    pub buffer: ZoneBuffer,
    pub scope: HandleScope,
    pub builder: WasmModuleBuilder,
    pub sigs: TestSignatures,
}

rt::derives!(WasmUseCounterTest, base: WithZoneMixin<WithInternalIsolateMixin<WithContextMixin<WithIsolateScopeMixinCompileType>>>);

impl WasmUseCounterTest {
    #[inline]
    pub unsafe fn destroy(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WASM_USE_COUNTER_TEST_VTABLE));
        self.m().base_with_param_interface.vptr = Ptr::new(rt::table!(WASM_USE_COUNTER_TEST_VTABLE, 1));
        self.builder.destroy();
        self.scope.destroy();
        WithZoneMixin::<WithInternalIsolateMixin<WithContextMixin<WithIsolateScopeMixinCompileType>>>::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self) {
        WithZoneMixin::<WithInternalIsolateMixin<WithContextMixin<WithIsolateScopeMixinCompileType>>>::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WASM_USE_COUNTER_TEST_VTABLE));
        self.m().base_with_param_interface.vptr = Ptr::new(rt::table!(WASM_USE_COUNTER_TEST_VTABLE, 1));
        self.m().buffer = ZoneBuffer::new(self.zone(), ZoneBuffer::INITIAL_SIZE);
        self.m().scope = HandleScope::new(self.isolate_compile_type());
        self.builder.construct(self.zone());
        self.isolate_compile_type().set_use_counter_callback(Some(|isolate: *mut Isolate, feature: u32| {
            let feature = UseCounterFeature::from_raw(feature);
            let p = Self::get_use_counter_map().index_copy_5(feature.p());
            *p.m() = (*p).wrapping_add(1);
        }));
    }

    #[inline]
    pub unsafe fn add_function(&self, body: initializer_list<u8>) {
        self.add_function_function_sig(TestSignatures::v_i(), body);
    }

    #[inline]
    pub unsafe fn add_function_function_sig(&self, sig: Ptr<FunctionSig>, body: initializer_list<u8>) {
        let f = self.builder.add_function(sig);
        f.emit_code(body);
        self.builder.write_to(self.buffer.p());
    }

    #[inline]
    pub unsafe fn compile(&self) {
        rt::local!(bytes, UniqueArray<u8>);
        {
            rt::object!(UniqueArray<u8>, t = unique_copy_of_zone_buffer(self.buffer.p()));
            bytes.construct_2(t);
        }
        let _bytes = rt::guard(bytes);
        match *WithParamInterface::<CompileType>::get_param() {
            CompileType::Sync => {
                let a = self.isolate_compile_type();
                rt::object!(t = UniqueArray::<u8>::construct(bytes));
                WasmCompileHelper::sync_compile(a, t);
            }
            CompileType::Async => {
                let a = self.isolate_compile_type();
                rt::object!(t = UniqueArray::<u8>::construct(bytes));
                WasmCompileHelper::async_compile(a, t);
            }
            CompileType::Streaming => {
                WasmCompileHelper::streaming_compile(self.isolate_compile_type(), Vector::from_span(bytes.as_span()));
            }
        }
    }

    #[inline]
    pub unsafe fn check_use_counters(&self, use_counters: initializer_list<pair<UseCounterFeature, i32>>) {
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(UnorderedElementsAreArrayMatcher, t = unordered_elements_are_array(use_counters));
            rt::object!(
                PredicateFormatterFromMatcher<UnorderedElementsAreArrayMatcher>,
                t_2 = make_predicate_formatter_from_matcher_2::<UnorderedElementsAreArrayMatcher>(t)
            );
            t_2.call_2::<MapI32UseCounterFeature, (), (), 0>(
                gtest_ar.p(),
                c"GetUseCounterMap()".p(),
                Self::get_use_counter_map(),
            );
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/wasm/wasm-usecounters.cc".p(),
                    62,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }

    #[inline]
    pub unsafe fn builder(&self) -> Ptr<WasmModuleBuilder> { self.builder.p() }

    #[inline]
    pub unsafe fn get_use_counter_map() -> Ptr<MapI32UseCounterFeature> {
        if GLOBAL_USE_COUNTER_MAP_GUARD.begin() {
            GLOBAL_USE_COUNTER_MAP.p().construct();
            rt::at_exit!(GLOBAL_USE_COUNTER_MAP.p());
            GLOBAL_USE_COUNTER_MAP_GUARD.end();
        }
        GLOBAL_USE_COUNTER_MAP.p()
    }
}

pub static GLOBAL_USE_COUNTER_MAP: rt::Global<MapI32UseCounterFeature> = rt::Global::zeroed();

pub static GLOBAL_USE_COUNTER_MAP_GUARD: rt::StaticGuard = rt::StaticGuard::new();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmUseCounterTestVtable {
    pub destroy: unsafe fn(*mut WasmUseCounterTest),
    pub delete: unsafe fn(*mut WasmUseCounterTest),
    pub set_up: unsafe fn(*mut WasmUseCounterTest),
    pub tear_down: unsafe fn(*mut WasmUseCounterTest),
    pub test_body: unsafe fn(*mut WasmUseCounterTest),
    pub setup: unsafe fn(*mut WasmUseCounterTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_USE_COUNTER_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmUseCounterTestVtable>,
    rt::VTable<WithParamInterfaceVtable<CompileType>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WasmUseCounterTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(WasmUseCounterTest, base.base.base.base.base.base.base.base_with_param_interface)
            as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<CompileType> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(WasmUseCounterTest, base.base.base.base.base.base.base.base_with_param_interface))
                    .cast::<WasmUseCounterTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(WasmUseCounterTest, base.base.base.base.base.base.base.base_with_param_interface))
                    .cast::<WasmUseCounterTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(
                            WasmUseCounterTest,
                            base.base.base.base.base.base.base.base_with_param_interface
                        ))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

pub unsafe fn print_compile_type(ret: Ptr<string>, compile_type: TestParamInfo<CompileType>) {
    match compile_type.param {
        CompileType::Sync => {
            *ret.m() = string::with_value(c"Sync".p(), rt::zeroed!(allocator<i8>));
        }
        CompileType::Async => {
            *ret.m() = string::with_value(c"Async".p(), rt::zeroed!(allocator<i8>));
        }
        CompileType::Streaming => {
            *ret.m() = string::with_value(c"Streaming".p(), rt::zeroed!(allocator<i8>));
        }
    }
}

pub unsafe fn gtest_compile_types_wasm_use_counter_test_eval_generate_name_plain(
    p0: *mut string,
    p1: *const TestParamInfo<CompileType>,
) {
    gtest_compile_types_wasm_use_counter_test_eval_generate_name_(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn gtest_compile_types_wasm_use_counter_test_eval_generate_name_(
    ret: Ptr<string>,
    info: Ptr<TestParamInfo<CompileType>>,
) {
    always_false();
    print_compile_type(ret, *info);
}

pub unsafe fn gtest_compile_types_wasm_use_counter_test_eval_generator_plain(p0: *mut ParamGenerator<CompileType>) {
    gtest_compile_types_wasm_use_counter_test_eval_generator_(Ptr::new(p0))
}

pub unsafe fn gtest_compile_types_wasm_use_counter_test_eval_generator_(ret: Ptr<ParamGenerator<CompileType>>) {
    values_with_3_args(CompileType::Sync, CompileType::Async, CompileType::Streaming).to_param_generator(ret);
}

pub static GTEST_COMPILE_TYPES_WASM_USE_COUNTER_TEST_DUMMY: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_gtest_compile_types_wasm_use_counter_test_dummy() {
    *GTEST_COMPILE_TYPES_WASM_USE_COUNTER_TEST_DUMMY.p().m() = {
        UnitTest::get_instance()
            .parameterized_test_registry()
            .get_test_suite_pattern_holder_wasm_use_counter_test(
                Ptr::to(&mut rt::scoped(string::with_value(c"WasmUseCounterTest".p(), rt::zeroed!(allocator<i8>))).0),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/wasm/wasm-usecounters.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        97,
                    ))
                    .0,
                ),
            )
            .add_test_suite_instantiation(
                Ptr::to(&mut rt::scoped(string::with_value(c"CompileTypes".p(), rt::zeroed!(allocator<i8>))).0),
                Some(gtest_compile_types_wasm_use_counter_test_eval_generator_plain),
                Some(gtest_compile_types_wasm_use_counter_test_eval_generate_name_plain),
                c"../../test/unittests/wasm/wasm-usecounters.cc".p(),
                97,
            )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmUseCounterTestSimpleModuleTest {
    pub base: WasmUseCounterTest,
}

rt::derives!(WasmUseCounterTestSimpleModuleTest, base: WasmUseCounterTest);

impl WasmUseCounterTestSimpleModuleTest {
    pub unsafe fn test_body(&self) {
        self.add_function(initializer_list::of(&[EXPR_END as u8]));
        self.compile();
        self.check_use_counters(initializer_list::of(&[pair::<UseCounterFeature, i32>::with_u1(
            UseCounterFeature::WasmModuleCompilation,
            1,
        )]));
    }
}

pub static GTEST_REGISTERING_DUMMY: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_gtest_registering_dummy() {
    *GTEST_REGISTERING_DUMMY.p().m() = WasmUseCounterTestSimpleModuleTest::add_to_registry();
}

impl WasmUseCounterTestSimpleModuleTest {
    #[inline]
    pub unsafe fn destroy(&self) { WasmUseCounterTest::destroy(self); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        UnitTest::get_instance()
            .parameterized_test_registry()
            .get_test_suite_pattern_holder_wasm_use_counter_test(
                Ptr::to(&mut rt::scoped(string::with_value(c"WasmUseCounterTest".p(), rt::zeroed!(allocator<i8>))).0),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/wasm/wasm-usecounters.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        99,
                    ))
                    .0,
                ),
            )
            .add_test_pattern(
                c"WasmUseCounterTest".p(),
                c"SimpleModule".p(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactory<Self, CompileType>>())
                        .cast::<TestMetaFactory<Self, CompileType>>(),
                    TestMetaFactory::<Self, CompileType>::new(),
                )
                .cast(),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/wasm/wasm-usecounters.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        99,
                    ))
                    .0,
                ),
            );
        0
    }

    #[inline]
    pub unsafe fn construct(&self) {
        WasmUseCounterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WASM_USE_COUNTER_TEST_SIMPLE_MODULE_TEST_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(WASM_USE_COUNTER_TEST_SIMPLE_MODULE_TEST_VTABLE, 1));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmUseCounterTestSimpleModuleTestVtable {
    pub destroy: unsafe fn(*mut WasmUseCounterTestSimpleModuleTest),
    pub delete: unsafe fn(*mut WasmUseCounterTestSimpleModuleTest),
    pub set_up: unsafe fn(*mut WasmUseCounterTestSimpleModuleTest),
    pub tear_down: unsafe fn(*mut WasmUseCounterTestSimpleModuleTest),
    pub test_body: unsafe fn(*mut WasmUseCounterTestSimpleModuleTest),
    pub setup: unsafe fn(*mut WasmUseCounterTestSimpleModuleTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_USE_COUNTER_TEST_SIMPLE_MODULE_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmUseCounterTestSimpleModuleTestVtable>,
    rt::VTable<WithParamInterfaceVtable<CompileType>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WasmUseCounterTestSimpleModuleTestVtable {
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
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            WasmUseCounterTestSimpleModuleTest,
            base.base.base.base.base.base.base.base.base_with_param_interface
        ) as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<CompileType> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        WasmUseCounterTestSimpleModuleTest,
                        base.base.base.base.base.base.base.base.base_with_param_interface
                    ))
                    .cast::<WasmUseCounterTestSimpleModuleTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        WasmUseCounterTestSimpleModuleTest,
                        base.base.base.base.base.base.base.base.base_with_param_interface
                    ))
                    .cast::<WasmUseCounterTestSimpleModuleTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(
                            WasmUseCounterTestSimpleModuleTest,
                            base.base.base.base.base.base.base.base.base_with_param_interface
                        ))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmUseCounterTestMemory64Test {
    pub base: WasmUseCounterTest,
}

rt::derives!(WasmUseCounterTestMemory64Test, base: WasmUseCounterTest);

impl WasmUseCounterTestMemory64Test {
    pub unsafe fn test_body(&self) {
        self.builder().add_memory64_with_max_pages(1, 1);
        self.add_function(initializer_list::of(&[EXPR_END as u8]));
        self.compile();
        self.check_use_counters(initializer_list::of(&[
            pair::<UseCounterFeature, i32>::with_u1(UseCounterFeature::WasmModuleCompilation, 1),
            pair::<UseCounterFeature, i32>::with_u1(UseCounterFeature::WasmMemory64, 1),
        ]));
    }
}

pub static WASM_USE_COUNTER_TEST_MEMORY64_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_wasm_use_counter_test_memory64_test_gtest_registering_dummy() {
    *WASM_USE_COUNTER_TEST_MEMORY64_TEST_GTEST_REGISTERING_DUMMY.p().m() =
        WasmUseCounterTestMemory64Test::add_to_registry();
}

impl WasmUseCounterTestMemory64Test {
    #[inline]
    pub unsafe fn destroy(&self) { WasmUseCounterTest::destroy(self); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        UnitTest::get_instance()
            .parameterized_test_registry()
            .get_test_suite_pattern_holder_wasm_use_counter_test(
                Ptr::to(&mut rt::scoped(string::with_value(c"WasmUseCounterTest".p(), rt::zeroed!(allocator<i8>))).0),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/wasm/wasm-usecounters.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        105,
                    ))
                    .0,
                ),
            )
            .add_test_pattern(
                c"WasmUseCounterTest".p(),
                c"Memory64".p(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactory<Self, CompileType>>())
                        .cast::<TestMetaFactory<Self, CompileType>>(),
                    TestMetaFactory::<Self, CompileType>::new(),
                )
                .cast(),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/wasm/wasm-usecounters.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        105,
                    ))
                    .0,
                ),
            );
        0
    }

    #[inline]
    pub unsafe fn construct(&self) {
        WasmUseCounterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WASM_USE_COUNTER_TEST_MEMORY64_TEST_VTABLE));
        self.m().base_with_param_interface.vptr = Ptr::new(rt::table!(WASM_USE_COUNTER_TEST_MEMORY64_TEST_VTABLE, 1));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmUseCounterTestMemory64TestVtable {
    pub destroy: unsafe fn(*mut WasmUseCounterTestMemory64Test),
    pub delete: unsafe fn(*mut WasmUseCounterTestMemory64Test),
    pub set_up: unsafe fn(*mut WasmUseCounterTestMemory64Test),
    pub tear_down: unsafe fn(*mut WasmUseCounterTestMemory64Test),
    pub test_body: unsafe fn(*mut WasmUseCounterTestMemory64Test),
    pub setup: unsafe fn(*mut WasmUseCounterTestMemory64Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_USE_COUNTER_TEST_MEMORY64_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmUseCounterTestMemory64TestVtable>,
    rt::VTable<WithParamInterfaceVtable<CompileType>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WasmUseCounterTestMemory64TestVtable {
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
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            WasmUseCounterTestMemory64Test,
            base.base.base.base.base.base.base.base.base_with_param_interface
        ) as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<CompileType> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        WasmUseCounterTestMemory64Test,
                        base.base.base.base.base.base.base.base.base_with_param_interface
                    ))
                    .cast::<WasmUseCounterTestMemory64Test>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        WasmUseCounterTestMemory64Test,
                        base.base.base.base.base.base.base.base.base_with_param_interface
                    ))
                    .cast::<WasmUseCounterTestMemory64Test>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(
                            WasmUseCounterTestMemory64Test,
                            base.base.base.base.base.base.base.base.base_with_param_interface
                        ))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmUseCounterTestMemory64TwiceTest {
    pub base: WasmUseCounterTest,
}

rt::derives!(WasmUseCounterTestMemory64TwiceTest, base: WasmUseCounterTest);

impl WasmUseCounterTestMemory64TwiceTest {
    pub unsafe fn test_body(&self) {
        self.builder().add_memory64_with_max_pages(1, 1);
        self.add_function(initializer_list::of(&[EXPR_END as u8]));
        self.compile();
        self.compile();
        self.check_use_counters(initializer_list::of(&[
            pair::<UseCounterFeature, i32>::with_u1(UseCounterFeature::WasmModuleCompilation, 2),
            pair::<UseCounterFeature, i32>::with_u1(UseCounterFeature::WasmMemory64, 2),
        ]));
    }
}

pub static WASM_USE_COUNTER_TEST_MEMORY64_TWICE_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_wasm_use_counter_test_memory64_twice_test_gtest_registering_dummy() {
    *WASM_USE_COUNTER_TEST_MEMORY64_TWICE_TEST_GTEST_REGISTERING_DUMMY.p().m() =
        WasmUseCounterTestMemory64TwiceTest::add_to_registry();
}

impl WasmUseCounterTestMemory64TwiceTest {
    #[inline]
    pub unsafe fn destroy(&self) { WasmUseCounterTest::destroy(self); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        UnitTest::get_instance()
            .parameterized_test_registry()
            .get_test_suite_pattern_holder_wasm_use_counter_test(
                Ptr::to(&mut rt::scoped(string::with_value(c"WasmUseCounterTest".p(), rt::zeroed!(allocator<i8>))).0),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/wasm/wasm-usecounters.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        112,
                    ))
                    .0,
                ),
            )
            .add_test_pattern(
                c"WasmUseCounterTest".p(),
                c"Memory64_Twice".p(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactory<Self, CompileType>>())
                        .cast::<TestMetaFactory<Self, CompileType>>(),
                    TestMetaFactory::<Self, CompileType>::new(),
                )
                .cast(),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/wasm/wasm-usecounters.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        112,
                    ))
                    .0,
                ),
            );
        0
    }

    #[inline]
    pub unsafe fn construct(&self) {
        WasmUseCounterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WASM_USE_COUNTER_TEST_MEMORY64_TWICE_TEST_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(WASM_USE_COUNTER_TEST_MEMORY64_TWICE_TEST_VTABLE, 1));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmUseCounterTestMemory64TwiceTestVtable {
    pub destroy: unsafe fn(*mut WasmUseCounterTestMemory64TwiceTest),
    pub delete: unsafe fn(*mut WasmUseCounterTestMemory64TwiceTest),
    pub set_up: unsafe fn(*mut WasmUseCounterTestMemory64TwiceTest),
    pub tear_down: unsafe fn(*mut WasmUseCounterTestMemory64TwiceTest),
    pub test_body: unsafe fn(*mut WasmUseCounterTestMemory64TwiceTest),
    pub setup: unsafe fn(*mut WasmUseCounterTestMemory64TwiceTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_USE_COUNTER_TEST_MEMORY64_TWICE_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmUseCounterTestMemory64TwiceTestVtable>,
    rt::VTable<WithParamInterfaceVtable<CompileType>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WasmUseCounterTestMemory64TwiceTestVtable {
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
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            WasmUseCounterTestMemory64TwiceTest,
            base.base.base.base.base.base.base.base.base_with_param_interface
        ) as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<CompileType> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        WasmUseCounterTestMemory64TwiceTest,
                        base.base.base.base.base.base.base.base.base_with_param_interface
                    ))
                    .cast::<WasmUseCounterTestMemory64TwiceTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        WasmUseCounterTestMemory64TwiceTest,
                        base.base.base.base.base.base.base.base.base_with_param_interface
                    ))
                    .cast::<WasmUseCounterTestMemory64TwiceTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(
                            WasmUseCounterTestMemory64TwiceTest,
                            base.base.base.base.base.base.base.base.base_with_param_interface
                        ))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmUseCounterTestMemory64AndRefTypesTest {
    pub base: WasmUseCounterTest,
}

rt::derives!(WasmUseCounterTestMemory64AndRefTypesTest, base: WasmUseCounterTest);

impl WasmUseCounterTestMemory64AndRefTypesTest {
    pub unsafe fn test_body(&self) {
        self.builder().add_memory64_with_max_pages(1, 1);
        self.add_function(initializer_list::of(&[EXPR_REF_NULL as u8, FUNC_REF_CODE, EXPR_DROP as u8, EXPR_END as u8]));
        self.compile();
        self.check_use_counters(initializer_list::of(&[
            pair::<UseCounterFeature, i32>::with_u1(UseCounterFeature::WasmModuleCompilation, 1),
            pair::<UseCounterFeature, i32>::with_u1(UseCounterFeature::WasmMemory64, 1),
            pair::<UseCounterFeature, i32>::with_u1(UseCounterFeature::WasmRefTypes, 1),
        ]));
    }
}

pub static WASM_USE_COUNTER_TEST_MEMORY64_AND_REF_TYPES_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_wasm_use_counter_test_memory64_and_ref_types_test_gtest_registering_dummy() {
    *WASM_USE_COUNTER_TEST_MEMORY64_AND_REF_TYPES_TEST_GTEST_REGISTERING_DUMMY.p().m() =
        WasmUseCounterTestMemory64AndRefTypesTest::add_to_registry();
}

impl WasmUseCounterTestMemory64AndRefTypesTest {
    #[inline]
    pub unsafe fn destroy(&self) { WasmUseCounterTest::destroy(self); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        UnitTest::get_instance()
            .parameterized_test_registry()
            .get_test_suite_pattern_holder_wasm_use_counter_test(
                Ptr::to(&mut rt::scoped(string::with_value(c"WasmUseCounterTest".p(), rt::zeroed!(allocator<i8>))).0),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/wasm/wasm-usecounters.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        120,
                    ))
                    .0,
                ),
            )
            .add_test_pattern(
                c"WasmUseCounterTest".p(),
                c"Memory64AndRefTypes".p(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactory<Self, CompileType>>())
                        .cast::<TestMetaFactory<Self, CompileType>>(),
                    TestMetaFactory::<Self, CompileType>::new(),
                )
                .cast(),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/wasm/wasm-usecounters.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        120,
                    ))
                    .0,
                ),
            );
        0
    }

    #[inline]
    pub unsafe fn construct(&self) {
        WasmUseCounterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_USE_COUNTER_TEST_MEMORY64_AND_REF_TYPES_TEST_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(WASM_USE_COUNTER_TEST_MEMORY64_AND_REF_TYPES_TEST_VTABLE, 1));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmUseCounterTestMemory64AndRefTypesTestVtable {
    pub destroy: unsafe fn(*mut WasmUseCounterTestMemory64AndRefTypesTest),
    pub delete: unsafe fn(*mut WasmUseCounterTestMemory64AndRefTypesTest),
    pub set_up: unsafe fn(*mut WasmUseCounterTestMemory64AndRefTypesTest),
    pub tear_down: unsafe fn(*mut WasmUseCounterTestMemory64AndRefTypesTest),
    pub test_body: unsafe fn(*mut WasmUseCounterTestMemory64AndRefTypesTest),
    pub setup: unsafe fn(*mut WasmUseCounterTestMemory64AndRefTypesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_USE_COUNTER_TEST_MEMORY64_AND_REF_TYPES_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmUseCounterTestMemory64AndRefTypesTestVtable>,
    rt::VTable<WithParamInterfaceVtable<CompileType>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WasmUseCounterTestMemory64AndRefTypesTestVtable {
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
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            WasmUseCounterTestMemory64AndRefTypesTest,
            base.base.base.base.base.base.base.base.base_with_param_interface
        ) as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<CompileType> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        WasmUseCounterTestMemory64AndRefTypesTest,
                        base.base.base.base.base.base.base.base.base_with_param_interface
                    ))
                    .cast::<WasmUseCounterTestMemory64AndRefTypesTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        WasmUseCounterTestMemory64AndRefTypesTest,
                        base.base.base.base.base.base.base.base.base_with_param_interface
                    ))
                    .cast::<WasmUseCounterTestMemory64AndRefTypesTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(
                            WasmUseCounterTestMemory64AndRefTypesTest,
                            base.base.base.base.base.base.base.base.base_with_param_interface
                        ))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmUseCounterTestRefTestTest {
    pub base: WasmUseCounterTest,
}

rt::derives!(WasmUseCounterTestRefTestTest, base: WasmUseCounterTest);

impl WasmUseCounterTestRefTestTest {
    pub unsafe fn test_body(&self) {
        let type_builder =
            BuilderImpl::<StructType, ValueType, Zone>::new(self.zone(), 1, false, SharedFlag::new(false));
        type_builder.add_field(WASM_I32.to_value_type(), true, 0);
        let type_idx =
            self.builder().add_struct_type(type_builder.build(ComputeOffsets::ComputeOffsets), true, NO_SUPER_TYPE);
        let mut reps: [ValueType; 2] = [WASM_I32.to_value_type(), WASM_ANY_REF.to_value_type()];
        let mut sig = FunctionSig::new(1, 1, reps.p().cast());
        self.add_function_function_sig(
            sig.p(),
            initializer_list::of(&[
                EXPR_LOCAL_GET as u8,
                0,
                GC_PREFIX as u8,
                EXPR_REF_TEST as u8,
                to_byte(type_idx.index as i32),
                EXPR_END as u8,
            ]),
        );
        self.compile();
        self.check_use_counters(initializer_list::of(&[
            pair::<UseCounterFeature, i32>::with_u1(UseCounterFeature::WasmModuleCompilation, 1),
            pair::<UseCounterFeature, i32>::with_u1(UseCounterFeature::WasmGC, 1),
        ]));
    }
}

pub static WASM_USE_COUNTER_TEST_REF_TEST_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_wasm_use_counter_test_ref_test_test_gtest_registering_dummy() {
    *WASM_USE_COUNTER_TEST_REF_TEST_TEST_GTEST_REGISTERING_DUMMY.p().m() =
        WasmUseCounterTestRefTestTest::add_to_registry();
}

impl WasmUseCounterTestRefTestTest {
    #[inline]
    pub unsafe fn destroy(&self) { WasmUseCounterTest::destroy(self); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        UnitTest::get_instance()
            .parameterized_test_registry()
            .get_test_suite_pattern_holder_wasm_use_counter_test(
                Ptr::to(&mut rt::scoped(string::with_value(c"WasmUseCounterTest".p(), rt::zeroed!(allocator<i8>))).0),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/wasm/wasm-usecounters.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        129,
                    ))
                    .0,
                ),
            )
            .add_test_pattern(
                c"WasmUseCounterTest".p(),
                c"RefTest".p(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactory<Self, CompileType>>())
                        .cast::<TestMetaFactory<Self, CompileType>>(),
                    TestMetaFactory::<Self, CompileType>::new(),
                )
                .cast(),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/wasm/wasm-usecounters.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        129,
                    ))
                    .0,
                ),
            );
        0
    }

    #[inline]
    pub unsafe fn construct(&self) {
        WasmUseCounterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WASM_USE_COUNTER_TEST_REF_TEST_TEST_VTABLE));
        self.m().base_with_param_interface.vptr = Ptr::new(rt::table!(WASM_USE_COUNTER_TEST_REF_TEST_TEST_VTABLE, 1));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmUseCounterTestRefTestTestVtable {
    pub destroy: unsafe fn(*mut WasmUseCounterTestRefTestTest),
    pub delete: unsafe fn(*mut WasmUseCounterTestRefTestTest),
    pub set_up: unsafe fn(*mut WasmUseCounterTestRefTestTest),
    pub tear_down: unsafe fn(*mut WasmUseCounterTestRefTestTest),
    pub test_body: unsafe fn(*mut WasmUseCounterTestRefTestTest),
    pub setup: unsafe fn(*mut WasmUseCounterTestRefTestTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_USE_COUNTER_TEST_REF_TEST_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmUseCounterTestRefTestTestVtable>,
    rt::VTable<WithParamInterfaceVtable<CompileType>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WasmUseCounterTestRefTestTestVtable {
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
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            WasmUseCounterTestRefTestTest,
            base.base.base.base.base.base.base.base.base_with_param_interface
        ) as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<CompileType> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        WasmUseCounterTestRefTestTest,
                        base.base.base.base.base.base.base.base.base_with_param_interface
                    ))
                    .cast::<WasmUseCounterTestRefTestTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        WasmUseCounterTestRefTestTest,
                        base.base.base.base.base.base.base.base.base_with_param_interface
                    ))
                    .cast::<WasmUseCounterTestRefTestTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(
                            WasmUseCounterTestRefTestTest,
                            base.base.base.base.base.base.base.base.base_with_param_interface
                        ))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmUseCounterTestStructNewTest {
    pub base: WasmUseCounterTest,
}

rt::derives!(WasmUseCounterTestStructNewTest, base: WasmUseCounterTest);

impl WasmUseCounterTestStructNewTest {
    pub unsafe fn test_body(&self) {
        let type_builder =
            BuilderImpl::<StructType, ValueType, Zone>::new(self.zone(), 1, false, SharedFlag::new(false));
        type_builder.add_field(WASM_I32.to_value_type(), true, 0);
        let type_idx =
            self.builder().add_struct_type(type_builder.build(ComputeOffsets::ComputeOffsets), true, NO_SUPER_TYPE);
        let struct_heap_type =
            HeapType::index(type_idx, SharedFlag::new(false), RefTypeKind::Struct, Exactness::AnySubtype);
        let struct_ref = ValueType::ref_(struct_heap_type);
        let mut reps: [ValueType; 1] = [struct_ref];
        let mut sig = FunctionSig::new(1, 0, reps.p().cast());
        self.add_function_function_sig(
            sig.p(),
            initializer_list::of(&[
                EXPR_I32_CONST as u8,
                (42 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((42i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((42i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_STRUCT_NEW as u8,
                to_byte(type_idx.index as i32),
                EXPR_END as u8,
            ]),
        );
        self.compile();
        self.check_use_counters(initializer_list::of(&[
            pair::<UseCounterFeature, i32>::with_u1(UseCounterFeature::WasmModuleCompilation, 1),
            pair::<UseCounterFeature, i32>::with_u1(UseCounterFeature::WasmGC, 1),
            pair::<UseCounterFeature, i32>::with_u1(UseCounterFeature::WasmGCAllocation, 1),
        ]));
    }
}

pub static WASM_USE_COUNTER_TEST_STRUCT_NEW_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_wasm_use_counter_test_struct_new_test_gtest_registering_dummy() {
    *WASM_USE_COUNTER_TEST_STRUCT_NEW_TEST_GTEST_REGISTERING_DUMMY.p().m() =
        WasmUseCounterTestStructNewTest::add_to_registry();
}

impl WasmUseCounterTestStructNewTest {
    #[inline]
    pub unsafe fn destroy(&self) { WasmUseCounterTest::destroy(self); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        UnitTest::get_instance()
            .parameterized_test_registry()
            .get_test_suite_pattern_holder_wasm_use_counter_test(
                Ptr::to(&mut rt::scoped(string::with_value(c"WasmUseCounterTest".p(), rt::zeroed!(allocator<i8>))).0),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/wasm/wasm-usecounters.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        142,
                    ))
                    .0,
                ),
            )
            .add_test_pattern(
                c"WasmUseCounterTest".p(),
                c"StructNew".p(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactory<Self, CompileType>>())
                        .cast::<TestMetaFactory<Self, CompileType>>(),
                    TestMetaFactory::<Self, CompileType>::new(),
                )
                .cast(),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/wasm/wasm-usecounters.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        142,
                    ))
                    .0,
                ),
            );
        0
    }

    #[inline]
    pub unsafe fn construct(&self) {
        WasmUseCounterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WASM_USE_COUNTER_TEST_STRUCT_NEW_TEST_VTABLE));
        self.m().base_with_param_interface.vptr = Ptr::new(rt::table!(WASM_USE_COUNTER_TEST_STRUCT_NEW_TEST_VTABLE, 1));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmUseCounterTestStructNewTestVtable {
    pub destroy: unsafe fn(*mut WasmUseCounterTestStructNewTest),
    pub delete: unsafe fn(*mut WasmUseCounterTestStructNewTest),
    pub set_up: unsafe fn(*mut WasmUseCounterTestStructNewTest),
    pub tear_down: unsafe fn(*mut WasmUseCounterTestStructNewTest),
    pub test_body: unsafe fn(*mut WasmUseCounterTestStructNewTest),
    pub setup: unsafe fn(*mut WasmUseCounterTestStructNewTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_USE_COUNTER_TEST_STRUCT_NEW_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmUseCounterTestStructNewTestVtable>,
    rt::VTable<WithParamInterfaceVtable<CompileType>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WasmUseCounterTestStructNewTestVtable {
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
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            WasmUseCounterTestStructNewTest,
            base.base.base.base.base.base.base.base.base_with_param_interface
        ) as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<CompileType> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        WasmUseCounterTestStructNewTest,
                        base.base.base.base.base.base.base.base.base_with_param_interface
                    ))
                    .cast::<WasmUseCounterTestStructNewTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        WasmUseCounterTestStructNewTest,
                        base.base.base.base.base.base.base.base.base_with_param_interface
                    ))
                    .cast::<WasmUseCounterTestStructNewTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(
                            WasmUseCounterTestStructNewTest,
                            base.base.base.base.base.base.base.base.base_with_param_interface
                        ))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));
