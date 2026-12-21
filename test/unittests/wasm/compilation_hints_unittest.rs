// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/compilation-hints-unittest.cc

use std::ptr;
use crate::include::v8_context::Context;
use crate::include::v8_local_handle::MaybeLocal;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{UniquePtrWasmCompilationHintsUnittestRecoverCompilationHintsTest, allocator, make_unique};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::base::vector::vector_of;
use crate::src::codegen::signature::FunctionSig;
use crate::src::compiler::wasm_compiler::compile_c_wasm_entry;
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2, direct_handle_tagged};
use crate::src::objects::code::Code;
use crate::src::objects::objects::Object;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::wasm::canonical_types::get_type_canonicalizer;
use crate::src::wasm::compilation_hints_generation::emit_compilation_hints_to_buffer;
use crate::src::wasm::module_compiler::TransitiveTypeFeedbackProcessor;
use crate::src::wasm::value_type::{
    CanonicalSig, Exactness, HeapType, ModuleTypeIndex, NO_SUPER_TYPE, RefTypeKind, ValueType,
};
use crate::src::wasm::wasm_arguments::CWasmArgumentsPacker;
use crate::src::wasm::wasm_code_manager::WasmCodeRefScope;
use crate::src::wasm::wasm_constants::{
    EXTERNAL_FUNCTION, OPTIMIZATION_PRIORITY_NOT_SPECIFIED_SENTINEL_STATIC, VOID_CODE, WASM_MAGIC, WASM_VERSION,
};
use crate::src::wasm::wasm_module_builder::{WasmFunctionBuilder, WasmModuleBuilder, ZoneBuffer};
use crate::src::wasm::wasm_objects::{WasmInstanceObject, WasmTrustedInstanceData};
use crate::src::wasm::wasm_opcodes::{
    EXPR_CALL_FUNCTION, EXPR_CALL_REF, EXPR_ELSE, EXPR_END, EXPR_I32_ADD, EXPR_I32_CONST, EXPR_I32_SUB, EXPR_IF,
    EXPR_LOCAL_GET, EXPR_LOCAL_SET, EXPR_REF_FUNC,
};
use crate::src::wasm::wasm_result::ErrorThrower;
use crate::src::zone::zone::Zone;
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::common::wasm::test_signatures::TestSignatures;
use crate::test_::common::wasm::wasm_module_runner::compile_and_instantiate_for_testing;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_wasm_compilation_hints_unittest;
use crate::test_::unittests::test_utils::{InternalTestWithIsolate, TestWithIsolateAndZone};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_2, expect_eq_3,
    expect_false,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::wasm::value_type::equivalent_numeric_sig};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCompilationHintsBuilder {
    pub sigs: TestSignatures,
    pub isolate: Ptr<Isolate>,
    pub zone: Ptr<Zone>,
    pub builder: WasmModuleBuilder,
    pub thrower: ErrorThrower,
    pub instance_object: DirectHandle<WasmInstanceObject>,
    pub trusted_instance_data: DirectHandle<WasmTrustedInstanceData>,
}

impl WasmCompilationHintsBuilder {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.thrower.destroy();
        self.builder.destroy();
    }

    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, zone: Ptr<Zone>) {
        self.m().isolate = isolate;
        self.m().zone = zone;
        self.builder.construct(zone);
        self.m().thrower = ErrorThrower::new(isolate, c"test wasm compilation hints".p());
        self.m().instance_object = <DirectHandle<WasmInstanceObject>>::new();
        self.m().trusted_instance_data = <DirectHandle<WasmTrustedInstanceData>>::new();
    }

    #[inline]
    pub unsafe fn define_signature(
        &self,
        sig: Ptr<FunctionSig>,
        supertype: ModuleTypeIndex,
        is_final: bool,
    ) -> HeapType {
        HeapType::index(
            self.builder.force_add_signature(sig, is_final, supertype),
            SharedFlag::new(false),
            RefTypeKind::Function,
            Exactness::AnySubtype,
        )
    }

    #[inline]
    pub unsafe fn define_function(
        &self,
        sig: Ptr<FunctionSig>,
        locals: initializer_list<ValueType>,
        code: initializer_list<u8>,
    ) -> u8 {
        self.define_function_impl(self.builder.add_function(sig), locals, code)
    }

    #[inline]
    pub unsafe fn define_function_module_type_index(
        &self,
        sig_index: ModuleTypeIndex,
        locals: initializer_list<ValueType>,
        code: initializer_list<u8>,
    ) -> u8 {
        self.define_function_impl(self.builder.add_function_module_type_index(sig_index), locals, code)
    }

    #[inline]
    pub unsafe fn add_export(&self, name: Ptr<i8>, index: u32) {
        self.builder.add_export_import_export_kind_code(string_view::from_value(name), EXTERNAL_FUNCTION, index);
    }

    #[inline]
    pub unsafe fn compile_module(&self) {
        let mut buffer = ZoneBuffer::new(self.zone, ZoneBuffer::INITIAL_SIZE);
        self.builder.write_to(buffer.p());
        let maybe_instance =
            compile_and_instantiate_for_testing(self.isolate, self.thrower.p(), vector_of(buffer.p()).to_vector());
        expect_false!(
            self.thrower.error(),
            c"../../test/unittests/wasm/compilation-hints-unittest.cc",
            c"thrower_.error()",
            58
        );
        self.m().instance_object = maybe_instance.to_handle_checked();
        self.m().trusted_instance_data =
            direct_handle_tagged::<WasmTrustedInstanceData, _, Handle_2<WasmTrustedInstanceData>>(
                self.instance_object.trusted_data(IsolateForSandbox::from_isolate(self.isolate)),
                self.isolate,
            );
    }

    #[inline]
    pub unsafe fn check_result(&self, function_index: u32, expected: i32, arg0: i32, arg1: i32) {
        let sig = self.lookup_canonical_sig_for(function_index);
        rt::dcheck!(equivalent_numeric_sig(sig, TestSignatures::i_ii()));
        rt::object!(packer = CWasmArgumentsPacker::construct(CWasmArgumentsPacker::total_size(sig) as usize));
        packer.push(arg0);
        packer.push(arg1);
        self.check_result_impl(function_index, sig, packer, expected);
    }

    #[inline]
    pub unsafe fn trusted_instance_data(&self) -> DirectHandle<WasmTrustedInstanceData> { self.trusted_instance_data }

    #[inline]
    pub unsafe fn define_function_impl(
        &self,
        fun: Ptr<WasmFunctionBuilder>,
        locals: initializer_list<ValueType>,
        code: initializer_list<u8>,
    ) -> u8 {
        for local in rt::values(locals.begin(), locals.end()) {
            fun.add_local(local);
        }
        fun.emit_code(code);
        fun.func_index() as u8
    }

    #[inline]
    pub unsafe fn call_function_impl(
        &self,
        function_index: u32,
        sig: Ptr<CanonicalSig>,
        packer: Ptr<CWasmArgumentsPacker>,
    ) {
        // The signature must be canonicalized.
        // DCHECK(get_type_canonicalizer()->Contains(sig));
        rt::object!(code_ref_scope = WasmCodeRefScope::construct());
        let wasm_call_target = self.trusted_instance_data.get_call_target(function_index);
        let object_ref =
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_wasm_instance_object(self.instance_object);
        let c_wasm_entry = <DirectHandle<Code>>::from_handle(compile_c_wasm_entry(self.isolate, sig));
        Execution::call_wasm(self.isolate, c_wasm_entry, wasm_call_target, object_ref, packer.argv());
    }

    #[inline]
    pub unsafe fn check_result_impl(
        &self,
        function_index: u32,
        sig: Ptr<CanonicalSig>,
        packer: Ptr<CWasmArgumentsPacker>,
        expected: i32,
    ) {
        self.call_function_impl(function_index, sig, packer);
        expect_false!(
            self.isolate.has_exception(),
            c"../../test/unittests/wasm/compilation-hints-unittest.cc",
            c"isolate_->has_exception()",
            111
        );
        packer.reset();
        expect_eq_2!(
            expected.p(),
            Ptr::to(&mut packer.pop::<i32>()),
            i32,
            i32,
            c"expected",
            c"packer->Pop<int32_t>()",
            c"../../test/unittests/wasm/compilation-hints-unittest.cc",
            113
        );
    }

    #[inline]
    pub unsafe fn lookup_canonical_sig_for(&self, function_index: u32) -> Ptr<CanonicalSig> {
        let module = self.instance_object.trusted_data(IsolateForSandbox::from_isolate(self.isolate)).module();
        let sig_id = module.canonical_sig_id(module.functions.index(function_index as usize).sig_index);
        get_type_canonicalizer().lookup_function_signature(sig_id)
    }
}

impl rt::Destroy for WasmCompilationHintsBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmCompilationHintsBuilder) { WasmCompilationHintsBuilder::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCompilationHintsUnittest {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(WasmCompilationHintsUnittest, base: TestWithIsolateAndZone);

impl WasmCompilationHintsUnittest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WASM_COMPILATION_HINTS_UNITTEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCompilationHintsUnittestVtable {
    pub destroy: unsafe fn(*mut WasmCompilationHintsUnittest),
    pub delete: unsafe fn(*mut WasmCompilationHintsUnittest),
    pub set_up: unsafe fn(*mut WasmCompilationHintsUnittest),
    pub tear_down: unsafe fn(*mut WasmCompilationHintsUnittest),
    pub test_body: unsafe fn(*mut WasmCompilationHintsUnittest),
    pub setup: unsafe fn(*mut WasmCompilationHintsUnittest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_COMPILATION_HINTS_UNITTEST_VTABLE: rt::Const<(rt::VTable<WasmCompilationHintsUnittestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WasmCompilationHintsUnittestVtable {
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
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCompilationHintsUnittestRecoverCompilationHintsTest {
    pub base: WasmCompilationHintsUnittest,
}

rt::derives!(WasmCompilationHintsUnittestRecoverCompilationHintsTest, base: WasmCompilationHintsUnittest);

impl WasmCompilationHintsUnittestRecoverCompilationHintsTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            compilation_hints_scope = FlagScope::<bool>::construct(V8_FLAGS.p().wasm_compilation_hints.p(), true)
        );
        rt::object!(
            wasm_generate_compilation_hints_scope =
                FlagScope::<bool>::construct(V8_FLAGS.p().wasm_generate_compilation_hints.p(), true)
        );
        rt::object!(wasm_tiering_budget_scope = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 5));
        Context::make(
            InternalTestWithIsolate::isolate(self).cast(),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        )
        .enter();
        rt::object!(
            builder = WasmCompilationHintsBuilder::construct(InternalTestWithIsolate::isolate(self), self.zone())
        );
        let module_sig_i_i = builder.define_signature(TestSignatures::i_i(), NO_SUPER_TYPE, false);
        let inc = builder.define_function_module_type_index(
            module_sig_i_i.ref_index(),
            initializer_list::new(),
            initializer_list::of(&[
                EXPR_LOCAL_GET as u8,
                0,
                EXPR_I32_CONST as u8,
                1 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_ADD as u8,
                EXPR_END as u8,
            ]),
        );
        let dec = builder.define_function_module_type_index(
            module_sig_i_i.ref_index(),
            initializer_list::new(),
            initializer_list::of(&[
                EXPR_LOCAL_GET as u8,
                0,
                EXPR_I32_CONST as u8,
                1 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_SUB as u8,
                EXPR_END as u8,
            ]),
        );
        // clang-format off
        let caller = builder.define_function(
            TestSignatures::i_ii(),
            initializer_list::of(&[ValueType::ref_null(module_sig_i_i)]),
            initializer_list::of(&[
                EXPR_LOCAL_GET as u8,
                0,
                EXPR_IF as u8,
                VOID_CODE,
                EXPR_REF_FUNC as u8,
                inc,
                EXPR_LOCAL_SET as u8,
                2,
                EXPR_ELSE as u8,
                EXPR_REF_FUNC as u8,
                dec,
                EXPR_LOCAL_SET as u8,
                2,
                EXPR_END as u8,
                EXPR_LOCAL_GET as u8,
                1,
                EXPR_LOCAL_GET as u8,
                2,
                EXPR_CALL_REF as u8,
                module_sig_i_i.ref_index().index as u8,
                EXPR_LOCAL_GET as u8,
                0,
                EXPR_IF as u8,
                module_sig_i_i.ref_index().index as u8,
                EXPR_LOCAL_GET as u8,
                1,
                EXPR_CALL_FUNCTION as u8,
                inc,
                EXPR_I32_ADD as u8,
                EXPR_END as u8,
                EXPR_END as u8,
            ]),
        );
        // clang-format on

        builder.add_export(c"inc".p(), inc as u32);
        builder.add_export(c"dec".p(), dec as u32);
        builder.add_export(c"caller".p(), caller as u32);
        builder.compile_module();
        builder.check_result(caller as u32, 9, 0, 10);
        builder.check_result(caller as u32, 9, 0, 10);
        builder.check_result(caller as u32, 9, 0, 10);
        builder.check_result(caller as u32, 9, 0, 10);
        builder.check_result(caller as u32, 22, 1, 10);
        builder.check_result(caller as u32, 22, 1, 10);
        // Emit compilation hints to a buffer.
        let mut buffer = ZoneBuffer::new(self.zone(), ZoneBuffer::INITIAL_SIZE);
        TransitiveTypeFeedbackProcessor::process_all(
            InternalTestWithIsolate::isolate(self),
            builder.trusted_instance_data().deref(),
        );
        buffer.write_u32(WASM_MAGIC);
        buffer.write_u32(WASM_VERSION);
        emit_compilation_hints_to_buffer(buffer.p(), builder.trusted_instance_data().native_module());
        // Now compile the new module emitted in {buffer}.
        rt::scoped!(
            ErrorThrower,
            thrower = ErrorThrower::new(InternalTestWithIsolate::isolate(self), c"test wasm compilation hints".p())
        );
        let maybe_instance = compile_and_instantiate_for_testing(
            InternalTestWithIsolate::isolate(self),
            thrower.p(),
            vector_of(buffer.p()).to_vector(),
        );
        expect_false!(
            thrower.error(),
            c"../../test/unittests/wasm/compilation-hints-unittest.cc",
            c"thrower.error()",
            200
        );
        let module = maybe_instance
            .to_handle_checked()
            .trusted_data(IsolateForSandbox::from_isolate(InternalTestWithIsolate::isolate(self)))
            .module();
        // Check compilation priorities.
        expect_eq!(
            Ptr::to(&mut 3),
            Ptr::to(&mut module.compilation_priorities.size()),
            usize,
            usize,
            c"size_t{3}",
            c"module->compilation_priorities.size()",
            c"../../test/unittests/wasm/compilation-hints-unittest.cc",
            206
        );
        let mut i: u32 = 0;
        while (i as usize) < module.compilation_priorities.size() {
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_u32(c"uint32_t{0}".p(), c"module->compilation_priorities.find(i)->second.compilation_priority".p(), Ptr::to(&mut 0), module.compilation_priorities.find_u32(i.p()).arrow().second.compilation_priority.p()));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/compilation-hints-unittest.cc".p(),
                            210,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            i = i.wrapping_add(1);
        }
        expect_eq!(
            OPTIMIZATION_PRIORITY_NOT_SPECIFIED_SENTINEL_STATIC.p(),
            module.compilation_priorities.find_u32(Ptr::to(&mut (inc as u32))).arrow().second.optimization_priority.p(),
            i32,
            i32,
            c"kOptimizationPriorityNotSpecifiedSentinel",
            c"module->compilation_priorities.find(inc)->second.optimization_priority",
            c"../../test/unittests/wasm/compilation-hints-unittest.cc",
            214
        );
        expect_eq!(
            OPTIMIZATION_PRIORITY_NOT_SPECIFIED_SENTINEL_STATIC.p(),
            module.compilation_priorities.find_u32(Ptr::to(&mut (dec as u32))).arrow().second.optimization_priority.p(),
            i32,
            i32,
            c"kOptimizationPriorityNotSpecifiedSentinel",
            c"module->compilation_priorities.find(dec)->second.optimization_priority",
            c"../../test/unittests/wasm/compilation-hints-unittest.cc",
            217
        );
        expect_eq!(
            Ptr::to(&mut 0),
            module
                .compilation_priorities
                .find_u32(Ptr::to(&mut (caller as u32)))
                .arrow()
                .second
                .optimization_priority
                .p(),
            i32,
            i32,
            c"0",
            c"module->compilation_priorities.find(caller) ->second.optimization_priority",
            c"../../test/unittests/wasm/compilation-hints-unittest.cc",
            219
        );
        // Check instruction frequencies.
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut module.instruction_frequencies.size()),
            usize,
            usize,
            c"size_t{1}",
            c"module->instruction_frequencies.size()",
            c"../../test/unittests/wasm/compilation-hints-unittest.cc",
            222
        );
        let caller_frequencies = module.instruction_frequencies.find(Ptr::to(&mut (caller as u32))).arrow().second.p();
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut caller_frequencies.size()),
            usize,
            usize,
            c"size_t{2}",
            c"caller_frequencies.size()",
            c"../../test/unittests/wasm/compilation-hints-unittest.cc",
            225
        );
        expect_eq_3!(
            Ptr::to(&mut 22),
            caller_frequencies.index(0).first.p(),
            c"uint32_t{22}",
            c"caller_frequencies[0].first",
            c"../../test/unittests/wasm/compilation-hints-unittest.cc",
            226
        );
        expect_eq!(
            Ptr::to(&mut 32),
            caller_frequencies.index(0).second.p(),
            u8,
            u8,
            c"uint8_t{32}",
            c"caller_frequencies[0].second",
            c"../../test/unittests/wasm/compilation-hints-unittest.cc",
            227
        );
        expect_eq_3!(
            Ptr::to(&mut 30),
            caller_frequencies.index(1).first.p(),
            c"uint32_t{30}",
            c"caller_frequencies[1].first",
            c"../../test/unittests/wasm/compilation-hints-unittest.cc",
            228
        );
        expect_eq!(
            Ptr::to(&mut 30),
            caller_frequencies.index(1).second.p(),
            u8,
            u8,
            c"uint8_t{30}",
            c"caller_frequencies[1].second",
            c"../../test/unittests/wasm/compilation-hints-unittest.cc",
            229
        );
        // Check call targets.
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut module.call_targets.size()),
            usize,
            usize,
            c"size_t{1}",
            c"module->call_targets.size()",
            c"../../test/unittests/wasm/compilation-hints-unittest.cc",
            232
        );
        let caller_targets = module.call_targets.find(Ptr::to(&mut (caller as u32))).arrow().second.p();
        // No call targets for direct calls.
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut caller_targets.size()),
            usize,
            usize,
            c"size_t{1}",
            c"caller_targets.size()",
            c"../../test/unittests/wasm/compilation-hints-unittest.cc",
            236
        );
        expect_eq_3!(
            Ptr::to(&mut 22),
            caller_targets.index(0).first.p(),
            c"uint32_t{22}",
            c"caller_targets[0].first",
            c"../../test/unittests/wasm/compilation-hints-unittest.cc",
            237
        );
        let call_targets_at_offset = caller_targets.index(0).second.p();
        expect_eq!(
            dec.p(),
            call_targets_at_offset.index(0).function_index.p(),
            u8,
            u32,
            c"dec",
            c"call_targets_at_offset[0].function_index",
            c"../../test/unittests/wasm/compilation-hints-unittest.cc",
            239
        );
        expect_eq_3!(
            Ptr::to(&mut 66),
            call_targets_at_offset.index(0).call_frequency_percent.p(),
            c"uint32_t{66}",
            c"call_targets_at_offset[0].call_frequency_percent",
            c"../../test/unittests/wasm/compilation-hints-unittest.cc",
            240
        );
        expect_eq!(
            inc.p(),
            call_targets_at_offset.index(1).function_index.p(),
            u8,
            u32,
            c"inc",
            c"call_targets_at_offset[1].function_index",
            c"../../test/unittests/wasm/compilation-hints-unittest.cc",
            241
        );
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_u32(c"uint32_t{33}".p(), c"call_targets_at_offset[1].call_frequency_percent".p(), Ptr::to(&mut 33), call_targets_at_offset.index(1).call_frequency_percent.p()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/wasm/compilation-hints-unittest.cc".p(),
                    242,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmCompilationHintsUnittest".p(), rt::zeroed!(allocator<i8>))).0), c"RecoverCompilationHints".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/compilation-hints-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 133)).0), get_type_id_wasm_compilation_hints_unittest(), SuiteApiResolver::<WasmCompilationHintsUnittest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/compilation-hints-unittest.cc".p(), 133), SuiteApiResolver::<WasmCompilationHintsUnittest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/compilation-hints-unittest.cc".p(), 133), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmCompilationHintsUnittestRecoverCompilationHintsTest>(TestFactoryImpl::<WasmCompilationHintsUnittestRecoverCompilationHintsTest>::new_wasm_compilation_hints_unittest_recover_compilation_hints_test())).0).release().cast())
    };
}

impl WasmCompilationHintsUnittestRecoverCompilationHintsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmCompilationHintsUnittest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_COMPILATION_HINTS_UNITTEST_RECOVER_COMPILATION_HINTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmCompilationHintsUnittest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCompilationHintsUnittestRecoverCompilationHintsTestVtable {
    pub destroy: unsafe fn(*mut WasmCompilationHintsUnittestRecoverCompilationHintsTest),
    pub delete: unsafe fn(*mut WasmCompilationHintsUnittestRecoverCompilationHintsTest),
    pub set_up: unsafe fn(*mut WasmCompilationHintsUnittestRecoverCompilationHintsTest),
    pub tear_down: unsafe fn(*mut WasmCompilationHintsUnittestRecoverCompilationHintsTest),
    pub test_body: unsafe fn(*mut WasmCompilationHintsUnittestRecoverCompilationHintsTest),
    pub setup:
        unsafe fn(*mut WasmCompilationHintsUnittestRecoverCompilationHintsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_COMPILATION_HINTS_UNITTEST_RECOVER_COMPILATION_HINTS_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmCompilationHintsUnittestRecoverCompilationHintsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WasmCompilationHintsUnittestRecoverCompilationHintsTestVtable {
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
