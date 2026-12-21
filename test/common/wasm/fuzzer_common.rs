// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/common/wasm/fuzzer-common.cc, test/common/wasm/fuzzer-common.h

use std::marker::PhantomData;
use std::ptr;
use crate::imports::{__errno_location, mincore, strcmp, strerror};
use crate::include::{v8_isolate, v8_local_handle};
use crate::include::v8_context::ContextScope;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_internal::GB;
use crate::include::v8_isolate::{GarbageCollectionType, IsolateScope};
use crate::include::v8_maybe::NewWithZone;
use crate::lib::iomanip;
use crate::lib::array::array;
use crate::lib::atomic::{AtomicBaseFalse, AtomicBool, MEMORY_ORDER_RELAXED, MEMORY_ORDER_SEQ_CST, __cxx_atomic_base_impl};
use crate::lib::initializer_list::{InitializerListWasmValue, initializer_list};
use crate::lib::iomanip::{print___iom_t6, setfill, setw};
use crate::lib::ios::{dec_plain, hex_plain};
use crate::lib::memory::{DefaultDeleteArray, UniquePtrArray, allocator, eq_unique_ptr_i8, eq_value_ptrrtcvoid, shared_ptr};
use crate::lib::optional::OptionalExecutionResult;
use crate::lib::ostream::{ostream, print_i8, print_str, print_string, shl, shl_3};
use crate::lib::sstream::ostringstream;
use crate::lib::string::{string, strstr_str};
use crate::lib::string_view::{eq, string_view};
use crate::lib::unordered_map::UnorderedMapUsizeUsize;
use crate::lib::unordered_set::UnorderedSetUsize;
use crate::lib::utility::pair;
use crate::lib::variant::{
    ImplPrintSymbol, UnionWasmValuePrintSymbol, __traits_2, get_if_mut_2, get_mut_wasm_value_2, variant_3,
};
use crate::lib::vector::{GlobalTrace, MemoryTrace, VectorWasmValuePair, VectorWasmValueVariant, vector};
use crate::src::base::logging::{check, check_eq, check_gt, check_not_null, check_with_msg_2, fatal, v8_fatal};
use crate::src::base::platform::platform::OS;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::base::unique_array::{UniqueArray, unique_copy_of};
use crate::src::base::vector::{Vector, vector_of, vector_of_2};
use crate::src::codegen::cpu_features::{CpuFeature, CpuFeatures};
use crate::src::copies::lib::ostream::endl_plain;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagList, V8_FLAGS};
use crate::src::handles::handles::{DirectHandle, DirectHandleVector, Handle, HandleScope};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::heap::DisableConservativeStackScanningScopeForTesting;
use crate::src::objects::backing_store::BackingStore;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::{
    HeapObject, is_string, is_tuple2, is_wasm_array, is_wasm_custom_map, is_wasm_func_ref, is_wasm_struct,
};
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::managed::CppGCManagedPtr;
use crate::src::objects::object_predicates::is_smi_object;
use crate::src::objects::objects::{Brief, Object};
use crate::src::objects::oddball_predicates::{is_null_object, is_wasm_null};
use crate::src::objects::string::String;
use crate::src::objects::struct_::Tuple2;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject};
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::utils::allocation::commit_page_size;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::wasm::baseline::liftoff_compiler::{LiftoffOptions, LocationKindForDeopt, execute_liftoff_compilation};
use crate::src::wasm::canonical_types::{TypeCanonicalizer, get_type_canonicalizer};
use crate::src::wasm::compilation_environment::CompilationEnv;
use crate::src::wasm::function_body_decoder::FunctionBody;
use crate::src::wasm::function_compiler::WasmCompilationResult;
use crate::src::wasm::module_compiler::{
    initialize_compilation_for_testing, tier_up_all_for_testing, validate_and_set_builtin_imports,
};
use crate::src::wasm::module_decoder::decode_wasm_module;
use crate::src::wasm::names_provider::NamesProvider;
use crate::src::wasm::string_builder_multiline::MultiLineStringBuilder;
use crate::src::wasm::wasm_code_manager::{NativeModule, WasmCodeManager, WasmCodeRefScope};
use crate::src::wasm::wasm_constants::{
    EXTERNAL_FUNCTION, EXTERN_REF_CODE, F32_CODE, I32_CODE, I64_CODE, TYPE_SECTION_CODE, WASM_ARRAY_TYPE_CODE,
    WASM_FUNCTION_TYPE_CODE, WASM_MAGIC, WASM_RECURSIVE_TYPE_GROUP_CODE, WASM_STRUCT_TYPE_CODE, WASM_SUBTYPE_CODE,
    WASM_VERSION,
};
use crate::src::wasm::wasm_engine::{WasmEngine, get_wasm_engine};
use crate::src::wasm::wasm_features::{CompileTimeImport, CompileTimeImports, WasmDetectedFeatures, WasmEnabledFeatures};
use crate::src::wasm::wasm_limits::MAX_MEMORY64_SIZE;
use crate::src::wasm::wasm_module::{ModuleWireBytes, WasmModule};
use crate::src::wasm::wasm_module_builder::ZoneBuffer;
use crate::src::wasm::wasm_objects::{
    WasmArray, WasmCustomMap, WasmExportedFunction, WasmFuncRef, WasmInstanceObject, WasmModuleObject, WasmStruct,
    WasmTableObject, WasmTrustedInstanceData,
};
use crate::src::wasm::wasm_result::{ErrorThrower, Result, WasmError};
use crate::src::wasm::wasm_tier::ForDebugging;
use crate::src::wasm::wasm_tracing::{
    GlobalTraceEntry, MemoryTraceEntry, get_wasm_traces_for_testing, print_global_trace_string_plain,
    print_memory_trace_string_plain,
};
use crate::src::wasm::wasm_value::WasmValue;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::common::wasm::wasm_module_runner::{
    call_wasm_function_for_testing, get_exported_function, make_default_arguments,
};
use crate::test_::fuzzer::fuzzer_support::FuzzerSupport;
use crate::tools::wasm::mjsunit_module_disassembler_impl::MjsunitModuleDis;
use rt::{Place as _, Ptr, Text as _};

pub const DEFAULT_MAX_FUZZER_EXECUTED_INSTRUCTIONS: i32 = 1_000_000;

pub const MAX_FUZZER_INPUT_SIZE: i32 = 512;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmExecutionFuzzer {
    pub vptr: Ptr<rt::Table>,
}

impl WasmExecutionFuzzer {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(WASM_EXECUTION_FUZZER_VTABLE)) } }

    #[inline]
    pub unsafe fn destroy(&self) {}

    #[inline(always)]
    pub unsafe fn dyn_max_input_size(&self) -> usize {
        ((*self.p().cast::<Ptr<WasmExecutionFuzzerVtable>>()).max_input_size)(self.p().raw())
    }

    #[inline]
    pub unsafe fn max_input_size(&self) -> usize { MAX_FUZZER_INPUT_SIZE as usize }

    #[inline(always)]
    pub unsafe fn generate_module(
        &self,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        data: Vector<u8>,
        buffer: Ptr<ZoneBuffer>,
    ) -> bool {
        ((*self.p().cast::<Ptr<WasmExecutionFuzzerVtable>>()).generate_module)(
            self.p().raw(),
            isolate.raw(),
            zone.raw(),
            data,
            buffer.raw(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmExecutionFuzzerVtable {
    pub destroy: unsafe fn(*mut WasmExecutionFuzzer),
    pub delete: unsafe fn(*mut WasmExecutionFuzzer),
    pub max_input_size: unsafe fn(*const WasmExecutionFuzzer) -> usize,
    pub generate_module:
        unsafe fn(*mut WasmExecutionFuzzer, *mut Isolate, *mut Zone, Vector<u8>, *mut ZoneBuffer) -> bool,
}

pub static WASM_EXECUTION_FUZZER_VTABLE: rt::Const<(rt::VTable<WasmExecutionFuzzerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WasmExecutionFuzzerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            max_input_size: |p0| unsafe { (*p0).max_input_size() },
            generate_module: |p0, p1, p2, p3, p4| rt::pure_virtual(),
        },
    },));

/// This has to come after windows.h.
pub unsafe fn compile_all_functions_for_reference_execution(
    native_module: Ptr<NativeModule>,
    max_steps: Ptr<i32>,
) -> bool {
    let module = native_module.module();
    rt::object!(code_ref_scope = WasmCodeRefScope::construct());
    rt::scoped!(CompilationEnv, env = CompilationEnv::for_module(native_module));
    let wire_bytes_accessor = ModuleWireBytes::new(native_module.wire_bytes());
    let mut i = module.num_imported_functions as usize;
    while i < module.functions.size() {
        {
            let func = module.functions.index(i);
            let func_code = wire_bytes_accessor.get_function_bytes(func);
            let func_body = FunctionBody::new(func.sig, func.code.offset(), func_code.begin(), func_code.end());
            rt::object!(
                WasmCompilationResult,
                result = execute_liftoff_compilation(
                    env.p(),
                    func_body.p(),
                    Ptr::to(&mut LiftoffOptions {
                        func_index: func.func_index as i32,
                        for_debugging: ForDebugging::ForDebugging,
                        counter_updates: native_module.counter_updates(),
                        detected_features: Ptr::null(),
                        breakpoints: Vector::new(),
                        dead_breakpoints: Vector::new(),
                        debug_sidetable: Ptr::null(),
                        max_steps,
                        deopt_info_bytecode_offset: u32::MAX,
                        deopt_location_kind: LocationKindForDeopt::None
                    })
                )
            );
            if !result.succeeded() {
                // Liftoff compilation can bailout on x64 / ia32 if SSE4.1 is unavailable.
                if !CpuFeatures::is_supported(CpuFeature::SSE4_1) {
                    return false;
                }
                fatal!(c"Liftoff compilation failed on a valid module. Run with --trace-wasm-decoder (in a debug build) to see why.");
            }
            native_module.publish_code(native_module.add_compiled_code(result));
        }
        i += 1;
    }
    true
}

pub unsafe fn values_equivalent(init_lhs: Ptr<WasmValue>, init_rhs: Ptr<WasmValue>, isolate: Ptr<Isolate>) -> bool {
    // Stack of elements to be checked.
    rt::scoped!(
        VectorWasmValuePair,
        cmp = VectorWasmValuePair::from_initializer_list_initializer_list(initializer_list::of(&[pair::<
            WasmValue,
            WasmValue,
        >::with_t1_wasm_value(
            init_lhs, init_rhs
        )]))
    );
    // Map of lhs objects we have already seen to their rhs object on the first
    // visit. This is needed to ensure a reasonable runtime for the check.
    // Example:
    //   (array.new $myArray 10 (array.new_default $myArray 10))
    // This creates a nested array where each outer array element is the same
    // inner array. Without memorizing the inner array, we'd end up performing
    // 100+ comparisons.
    rt::scoped!(UnorderedMapUsizeUsize, lhs_map = UnorderedMapUsizeUsize::new());
    let check_array = {
        let cmp = cmp.p();
        let lhs_map = lhs_map.p();
        move |lhs: Tagged<WasmArray>, rhs: Tagged<WasmArray>| -> bool {
            let pair { first: iter, second: inserted } =
                lhs_map.insert_move(Ptr::to(&mut pair::with_u1(lhs.base.base.ptr(), rhs.base.base.ptr())));
            if !inserted {
                return iter.second == rhs.base.base.ptr();
            }
            if !lhs.map().wasm_type_info().type_().eq(rhs.map().wasm_type_info().type_()) {
                return false;
            }
            if lhs.length() != rhs.length() {
                return false;
            }
            cmp.reserve(cmp.size().wrapping_add(lhs.length() as usize));
            let mut i: u32 = 0;
            while i < lhs.length() {
                cmp.emplace_back_with_2_args::<WasmValue, WasmValue, Ptr<WasmValue>, Ptr<WasmValue>>(
                    Ptr::to(&mut lhs.get_element(i)),
                    Ptr::to(&mut rhs.get_element(i)),
                );
                i += 1;
            }
            true
        }
    };
    let check_struct = ValuesEquivalentClosure { cmp: cmp.p(), lhs_map: lhs_map.p() };
    while !cmp.empty() {
        let pair { first: lhs, second: rhs } = *cmp.back_mut();
        cmp.pop_back();
        if !lhs.type_().eq(rhs.type_()) {
            return false;
        }
        // top, bottom, void can't get here.
        rt::check!(!lhs.type_().is_sentinel(), v8_fatal, c"!lhs.type().is_sentinel()");
        if lhs.type_().is_numeric() {
            if !lhs.eq(rhs.p()) {
                return false;
            }
            continue;
        }
        check!(lhs.type_().is_ref(), c"lhs.type().is_ref()");
        let lhs_ref = lhs.to_ref().deref_object();
        let rhs_ref = rhs.to_ref().deref_object();
        // Nulls and Smis can be compared by pointer equality.
        if is_null_object(lhs_ref) || is_wasm_null(lhs_ref) || is_smi_object(lhs_ref) {
            if rhs_ref.ne(lhs_ref.base) {
                return false;
            }
        } else if is_wasm_func_ref(lhs_ref) {
            if !is_wasm_func_ref(rhs_ref) {
                return false;
            }
            if cast::<WasmFuncRef, Object, _, Tagged<WasmFuncRef>>(lhs_ref)
                .internal(IsolateForSandbox::from_isolate(isolate))
                .function_index()
                != cast::<WasmFuncRef, Object, _, Tagged<WasmFuncRef>>(rhs_ref)
                    .internal(IsolateForSandbox::from_isolate(isolate))
                    .function_index()
            {
                return false;
            }
        } else if is_wasm_struct(lhs_ref) {
            if !is_wasm_struct(rhs_ref) {
                return false;
            }
            if !check_struct
                .call_wasm_struct(cast::<WasmStruct, Object, _, _>(lhs_ref), cast::<WasmStruct, Object, _, _>(rhs_ref))
            {
                return false;
            }
        } else if is_wasm_custom_map(lhs_ref) {
            if !is_wasm_custom_map(rhs_ref) {
                return false;
            }
            if !check_struct.call_wasm_custom_map(
                cast::<WasmCustomMap, Object, _, _>(lhs_ref),
                cast::<WasmCustomMap, Object, _, _>(rhs_ref),
            ) {
                return false;
            }
        } else if is_wasm_array(lhs_ref) {
            if !is_wasm_array(rhs_ref) {
                return false;
            }
            if !check_array(
                cast::<WasmArray, Object, _, Tagged<WasmArray>>(lhs_ref),
                cast::<WasmArray, Object, _, Tagged<WasmArray>>(rhs_ref),
            ) {
                return false;
            }
        } else if is_string(lhs_ref) {
            if !is_string(rhs_ref) {
                return false;
            }
            if !cast::<String, Object, _, Tagged<String>>(lhs_ref).equals(cast::<String, Object, _, _>(rhs_ref)) {
                return false;
            }
        } else {
            {
                rt::object!(t_2 = StdoutStream::construct());
                shl::<_, 2>(
                    shl_3::<_, Ptr<Brief>>(
                        shl::<_, 43>(t_2, Ptr::new(rt::literal(b"Equivalence checking not implemented for: \0"))),
                        Ptr::to(&mut Brief::new(lhs_ref.base)),
                    ),
                    Ptr::new(rt::literal(b"\n\0")),
                );
            }
            fatal!(
                c"Equivalence checking for instance type %d is not implemented (find printed object in output above)\n"
                    .p(),
                cast::<HeapObject, Object, _, TaggedHeapObject>(lhs_ref).map().instance_type() as i32
            );
        }
    }
    true
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValuesEquivalentClosure {
    pub cmp: Ptr<VectorWasmValuePair>,
    pub lhs_map: Ptr<UnorderedMapUsizeUsize>,
}

impl ValuesEquivalentClosure {
    #[inline]
    pub unsafe fn call_wasm_custom_map(&self, lhs: Tagged<WasmCustomMap>, rhs: Tagged<WasmCustomMap>) -> bool {
        let pair { first: iter, second: inserted } =
            self.lhs_map.insert_move(Ptr::to(&mut pair::with_u1(lhs.base.base.ptr(), rhs.base.base.ptr())));
        if !inserted {
            return iter.second == rhs.base.base.ptr();
        }
        if !lhs.map().wasm_type_info().type_().eq(rhs.map().wasm_type_info().type_()) {
            return false;
        }
        let type_ = get_type_canonicalizer().lookup_struct(lhs.map().wasm_type_info().type_index());
        let field_count = type_.field_count();
        for i in 0..field_count {
            self.cmp.emplace_back_with_2_args::<WasmValue, WasmValue, Ptr<WasmValue>, Ptr<WasmValue>>(
                Ptr::to(&mut lhs.get_field_value(i)),
                Ptr::to(&mut rhs.get_field_value(i)),
            );
        }
        true
    }

    #[inline]
    pub unsafe fn call_wasm_struct(&self, lhs: Tagged<WasmStruct>, rhs: Tagged<WasmStruct>) -> bool {
        let pair { first: iter, second: inserted } =
            self.lhs_map.insert_move(Ptr::to(&mut pair::with_u1(lhs.base.base.ptr(), rhs.base.base.ptr())));
        if !inserted {
            return iter.second == rhs.base.base.ptr();
        }
        if !lhs.map().wasm_type_info().type_().eq(rhs.map().wasm_type_info().type_()) {
            return false;
        }
        let type_ = get_type_canonicalizer().lookup_struct(lhs.map().wasm_type_info().type_index());
        let field_count = type_.field_count();
        for i in 0..field_count {
            self.cmp.emplace_back_with_2_args::<WasmValue, WasmValue, Ptr<WasmValue>, Ptr<WasmValue>>(
                Ptr::to(&mut lhs.get_field_value(i)),
                Ptr::to(&mut rhs.get_field_value(i)),
            );
        }
        true
    }
}

pub unsafe fn print_value(os: Ptr<ostream>, value: Ptr<WasmValue>) {
    rt::scoped!(
        VectorWasmValueVariant,
        print_stack = VectorWasmValueVariant::from_initializer_list(InitializerListWasmValue::of(&[variant_3::<
            __traits_2<WasmValue, PrintSymbol>,
            UnionWasmValuePrintSymbol,
        >::from_wasm_value(
            value
        )]))
    );
    rt::scoped!(UnorderedSetUsize, seen_objects = UnorderedSetUsize::new());
    while !print_stack.empty() {
        let mut task = *print_stack.back_mut();
        print_stack.pop_back();
        let symbol = get_if_mut_2::<PrintSymbol, WasmValue, _, _, _, Ptr<ImplPrintSymbol>>(task.p());
        if !symbol.is_null() {
            match *symbol {
                PrintSymbol::StructClose => {
                    print_str(os, c"}".p());
                }
                PrintSymbol::ArrayClose => {
                    print_str(os, c"]".p());
                }
                PrintSymbol::Comma => {
                    print_str(os, c", ".p());
                }
            }
        } else {
            let current_val = *get_mut_wasm_value_2::<WasmValue, _, 0>(task.p());
            if current_val.type_().is_numeric() {
                rt::object!(string, t = current_val.to_string());
                print_string(os, t);
            } else if current_val.type_().is_ref() {
                let ref_ = current_val.to_ref().deref_object();
                if is_null_object(ref_) || is_wasm_null(ref_) {
                    print_str(os, c"null".p());
                    continue;
                }
                if is_smi_object(ref_) || is_wasm_func_ref(ref_) {
                    {
                        let a = print_str(os, c"<".p());
                        rt::object!(string, t = current_val.to_string());
                        print_str(print_string(a, t), c">".p());
                    }
                    continue;
                }
                if seen_objects.count(Ptr::to(&mut ref_.ptr())) != 0 {
                    print_str(os, c"<repeat>".p());
                    continue;
                }
                seen_objects.insert(Ptr::to(&mut ref_.ptr()));
                let print_struct = PrintValueClosure { print_stack: print_stack.p(), os };
                if is_wasm_struct(ref_) {
                    print_struct.call_wasm_struct(cast::<WasmStruct, Object, _, _>(ref_));
                } else if is_wasm_custom_map(ref_) {
                    print_struct.call_wasm_custom_map(cast::<WasmCustomMap, Object, _, _>(ref_));
                } else if is_wasm_array(ref_) {
                    let array_ref = cast::<WasmArray, Object, _, Tagged<WasmArray>>(ref_);
                    let len = array_ref.length();
                    print_stack.push_back(Ptr::to(&mut variant_3::<
                        __traits_2<WasmValue, PrintSymbol>,
                        UnionWasmValuePrintSymbol,
                    >::new::<_, PrintSymbol>(
                        PrintSymbol::ArrayClose
                    )));
                    let mut i = len;
                    while {
                        let v = i;
                        i = v.wrapping_sub(1);
                        v
                    } > 0
                    {
                        print_stack.push_back(Ptr::to(&mut variant_3::<
                            __traits_2<WasmValue, PrintSymbol>,
                            UnionWasmValuePrintSymbol,
                        >::from_wasm_value(Ptr::to(
                            &mut array_ref.get_element(i),
                        ))));
                        if i > 0 {
                            print_stack.push_back(Ptr::to(&mut variant_3::<
                                __traits_2<WasmValue, PrintSymbol>,
                                UnionWasmValuePrintSymbol,
                            >::new::<_, PrintSymbol>(
                                PrintSymbol::Comma
                            )));
                        }
                    }
                    print_i8(os, b'[' as i8);
                } else {
                    let a = print_str(os, c"<".p());
                    rt::object!(string, t = current_val.to_string());
                    print_str(print_string(a, t), c">".p());
                }
            } else {
                print_str(os, c"?".p());
            }
        }
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PrintSymbol {
    StructClose,
    ArrayClose,
    Comma,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintValueClosure {
    pub print_stack: Ptr<VectorWasmValueVariant>,
    pub os: Ptr<ostream>,
}

impl PrintValueClosure {
    #[inline]
    pub unsafe fn call_wasm_custom_map(&self, ref_: Tagged<WasmCustomMap>) {
        let type_ = get_type_canonicalizer().lookup_struct(ref_.map().wasm_type_info().type_index());
        let count = type_.field_count();
        self.print_stack.push_back(Ptr::to(&mut variant_3::<
            __traits_2<WasmValue, PrintSymbol>,
            UnionWasmValuePrintSymbol,
        >::new::<_, PrintSymbol>(PrintSymbol::StructClose)));
        let mut i = count;
        while {
            let v = i;
            i = v.wrapping_sub(1);
            v
        } > 0
        {
            self.print_stack.push_back(Ptr::to(&mut variant_3::<
                __traits_2<WasmValue, PrintSymbol>,
                UnionWasmValuePrintSymbol,
            >::from_wasm_value(Ptr::to(
                &mut ref_.get_field_value(i),
            ))));
            if i > 0 {
                self.print_stack.push_back(Ptr::to(&mut variant_3::<
                    __traits_2<WasmValue, PrintSymbol>,
                    UnionWasmValuePrintSymbol,
                >::new::<_, PrintSymbol>(PrintSymbol::Comma)));
            }
        }
        print_i8(self.os, b'{' as i8);
    }

    #[inline]
    pub unsafe fn call_wasm_struct(&self, ref_: Tagged<WasmStruct>) {
        let type_ = get_type_canonicalizer().lookup_struct(ref_.map().wasm_type_info().type_index());
        let count = type_.field_count();
        self.print_stack.push_back(Ptr::to(&mut variant_3::<
            __traits_2<WasmValue, PrintSymbol>,
            UnionWasmValuePrintSymbol,
        >::new::<_, PrintSymbol>(PrintSymbol::StructClose)));
        let mut i = count;
        while {
            let v = i;
            i = v.wrapping_sub(1);
            v
        } > 0
        {
            self.print_stack.push_back(Ptr::to(&mut variant_3::<
                __traits_2<WasmValue, PrintSymbol>,
                UnionWasmValuePrintSymbol,
            >::from_wasm_value(Ptr::to(
                &mut ref_.get_field_value(i),
            ))));
            if i > 0 {
                self.print_stack.push_back(Ptr::to(&mut variant_3::<
                    __traits_2<WasmValue, PrintSymbol>,
                    UnionWasmValuePrintSymbol,
                >::new::<_, PrintSymbol>(PrintSymbol::Comma)));
            }
        }
        print_i8(self.os, b'{' as i8);
    }
}

pub unsafe fn compare_and_print_traces_global_trace_entry(
    trace: Ptr<GlobalTrace>,
    ref_trace: Ptr<GlobalTrace>,
    native_module: Ptr<NativeModule>,
    outs: Ptr<ostream>,
    print_entry: Option<unsafe fn(*const GlobalTraceEntry, *mut NativeModule, *mut ostream)>,
) {
    check_eq!(trace.size(), ref_trace.size(), c"trace.size() == ref_trace.size()");
    // If the trace is small enough, just print everything.
    if trace.size() <= MAX_TRACES_TO_PRINT {
        let mut mismatches: u32 = 0;
        let mut i: usize = 0;
        while i < trace.size() {
            if !(*trace.index(i)).eq(ref_trace.index(i)) {
                print_str(print_str(outs, c"Mismatch at line ".p()).shl_usize(i + 1), c"\n".p());
                print_str(outs, c"  Reference: ".p());
                rt::known(print_entry)(ref_trace.index(i).raw(), native_module.raw(), outs.raw());
                print_str(outs, c"\n  Actual:    ".p());
                rt::known(print_entry)(trace.index(i).raw(), native_module.raw(), outs.raw());
                mismatches = mismatches.wrapping_add(1);
            } else {
                rt::known(print_entry)(trace.index(i).raw(), native_module.raw(), outs.raw());
            }
            print_str(outs, c"\n".p());
            i += 1;
        }
        if mismatches == 0 {
            print_str(print_str(outs, c"Traces are identical (".p()).shl_usize(trace.size()), c" entries).\n".p());
        } else {
            print_str(
                print_str(print_str(outs, c"Found ".p()).shl_u32(mismatches), c" mismatches in ".p())
                    .shl_usize(trace.size()),
                c" entries.\n".p(),
            );
        }
        return;
    }
    // Get the indices of each mismatch.
    rt::scoped!(vector<usize, allocator<usize>>, mismatch_indices = vector::<usize, allocator<usize>>::new());
    let mut i: usize = 0;
    while i < trace.size() {
        if !(*trace.index(i)).eq(ref_trace.index(i)) {
            mismatch_indices.push_back_copy_usize_2(i);
        }
        i = i.wrapping_add(1);
    }
    // If there are no mismatches, print the start and end of the trace.
    if mismatch_indices.empty() {
        let half: usize = 50 / 2;
        for i in 0..half {
            rt::known(print_entry)(trace.index(i).raw(), native_module.raw(), outs.raw());
            print_str(outs, c"\n".p());
        }
        print_str(outs, c"[...]\n".p());
        let mut i = trace.size().wrapping_sub(half);
        while i < trace.size() {
            rt::known(print_entry)(trace.index(i).raw(), native_module.raw(), outs.raw());
            print_str(outs, c"\n".p());
            i += 1;
        }
        print_str(print_str(outs, c"Traces are identical (".p()).shl_usize(trace.size()), c" entries).\n".p());
        return;
    }
    // If there are mismatches, print the first mismatch with context and then the
    // rest of the mismatches.
    print_str(
        print_str(print_str(outs, c"Found ".p()).shl_usize(mismatch_indices.size()), c" mismatches in ".p())
            .shl_usize(trace.size()),
        c" entries.\n".p(),
    );
    let first_mismatch_idx = *mismatch_indices.index_mut(0);
    print_str(
        print_str(outs, c"\nContext around the first mismatch at line ".p())
            .shl_usize(first_mismatch_idx.wrapping_add(1)),
        c":\n".p(),
    );
    let start_context: usize = if first_mismatch_idx > FIRST_MISMATCH_CONTEXT_SIZE {
        first_mismatch_idx - FIRST_MISMATCH_CONTEXT_SIZE
    } else {
        0
    };
    let end_context = trace.size().min(first_mismatch_idx.wrapping_add(FIRST_MISMATCH_CONTEXT_SIZE).wrapping_add(1));
    for i in start_context..end_context {
        if !(*trace.index(i)).eq(ref_trace.index(i)) {
            print_str(print_str(outs, c"Mismatch at line ".p()).shl_usize(i + 1), c"\n".p());
            print_str(outs, c"  Reference: ".p());
            rt::known(print_entry)(ref_trace.index(i).raw(), native_module.raw(), outs.raw());
            print_str(outs, c"\n  Actual:    ".p());
            rt::known(print_entry)(trace.index(i).raw(), native_module.raw(), outs.raw());
            print_str(outs, c"\n".p());
        } else {
            print_str(print_str(outs, c"Match    at line ".p()).shl_usize(i + 1), c": ".p());
            rt::known(print_entry)(trace.index(i).raw(), native_module.raw(), outs.raw());
            print_str(outs, c"\n".p());
        }
    }
    // Print the rest of mismatches.
    let last_printed_idx_in_context = end_context.wrapping_sub(1);
    let mismatches_to_print = mismatch_indices.size().min(MAX_TRACES_TO_PRINT);
    for i in 1..mismatches_to_print {
        let current_mismatch_idx = *mismatch_indices.index_mut(i);
        // Skip if this mismatch was already shown in the initial context.
        if current_mismatch_idx <= last_printed_idx_in_context {
            continue;
        }
        // If there's a gap between this mismatch and the previous one, print
        // "[...]".
        if current_mismatch_idx > (*mismatch_indices.index_mut(i - 1)).wrapping_add(1) {
            print_str(outs, c"[...]\n".p());
        }
        print_str(print_str(outs, c"Mismatch at line ".p()).shl_usize(current_mismatch_idx.wrapping_add(1)), c"\n".p());
        print_str(outs, c"  Reference: ".p());
        rt::known(print_entry)(ref_trace.index(current_mismatch_idx).raw(), native_module.raw(), outs.raw());
        print_str(outs, c"\n  Actual:    ".p());
        rt::known(print_entry)(trace.index(current_mismatch_idx).raw(), native_module.raw(), outs.raw());
        print_str(outs, c"\n".p());
    }
    if mismatch_indices.size() > MAX_TRACES_TO_PRINT {
        print_str(
            print_str(outs, c"[... ".p()).shl_usize(mismatch_indices.size().wrapping_sub(MAX_TRACES_TO_PRINT)),
            c" more mismatches not shown]\n".p(),
        );
    }
}

pub unsafe fn compare_and_print_traces_memory_trace_entry(
    trace: Ptr<MemoryTrace>,
    ref_trace: Ptr<MemoryTrace>,
    native_module: Ptr<NativeModule>,
    outs: Ptr<ostream>,
    print_entry: Option<unsafe fn(*const MemoryTraceEntry, *mut NativeModule, *mut ostream)>,
) {
    check_eq!(trace.size(), ref_trace.size(), c"trace.size() == ref_trace.size()");
    // If the trace is small enough, just print everything.
    if trace.size() <= MAX_TRACES_TO_PRINT {
        let mut mismatches: u32 = 0;
        let mut i: usize = 0;
        while i < trace.size() {
            if !(*trace.index(i)).eq(ref_trace.index(i)) {
                print_str(print_str(outs, c"Mismatch at line ".p()).shl_usize(i + 1), c"\n".p());
                print_str(outs, c"  Reference: ".p());
                rt::known(print_entry)(ref_trace.index(i).raw(), native_module.raw(), outs.raw());
                print_str(outs, c"\n  Actual:    ".p());
                rt::known(print_entry)(trace.index(i).raw(), native_module.raw(), outs.raw());
                mismatches = mismatches.wrapping_add(1);
            } else {
                rt::known(print_entry)(trace.index(i).raw(), native_module.raw(), outs.raw());
            }
            print_str(outs, c"\n".p());
            i += 1;
        }
        if mismatches == 0 {
            print_str(print_str(outs, c"Traces are identical (".p()).shl_usize(trace.size()), c" entries).\n".p());
        } else {
            print_str(
                print_str(print_str(outs, c"Found ".p()).shl_u32(mismatches), c" mismatches in ".p())
                    .shl_usize(trace.size()),
                c" entries.\n".p(),
            );
        }
        return;
    }
    // Get the indices of each mismatch.
    rt::scoped!(vector<usize, allocator<usize>>, mismatch_indices = vector::<usize, allocator<usize>>::new());
    let mut i: usize = 0;
    while i < trace.size() {
        if !(*trace.index(i)).eq(ref_trace.index(i)) {
            mismatch_indices.push_back_copy_usize_2(i);
        }
        i = i.wrapping_add(1);
    }
    // If there are no mismatches, print the start and end of the trace.
    if mismatch_indices.empty() {
        let half: usize = 50 / 2;
        for i in 0..half {
            rt::known(print_entry)(trace.index(i).raw(), native_module.raw(), outs.raw());
            print_str(outs, c"\n".p());
        }
        print_str(outs, c"[...]\n".p());
        let mut i = trace.size().wrapping_sub(half);
        while i < trace.size() {
            rt::known(print_entry)(trace.index(i).raw(), native_module.raw(), outs.raw());
            print_str(outs, c"\n".p());
            i += 1;
        }
        print_str(print_str(outs, c"Traces are identical (".p()).shl_usize(trace.size()), c" entries).\n".p());
        return;
    }
    // If there are mismatches, print the first mismatch with context and then the
    // rest of the mismatches.
    print_str(
        print_str(print_str(outs, c"Found ".p()).shl_usize(mismatch_indices.size()), c" mismatches in ".p())
            .shl_usize(trace.size()),
        c" entries.\n".p(),
    );
    let first_mismatch_idx = *mismatch_indices.index_mut(0);
    print_str(
        print_str(outs, c"\nContext around the first mismatch at line ".p())
            .shl_usize(first_mismatch_idx.wrapping_add(1)),
        c":\n".p(),
    );
    let start_context: usize = if first_mismatch_idx > FIRST_MISMATCH_CONTEXT_SIZE {
        first_mismatch_idx - FIRST_MISMATCH_CONTEXT_SIZE
    } else {
        0
    };
    let end_context = trace.size().min(first_mismatch_idx.wrapping_add(FIRST_MISMATCH_CONTEXT_SIZE).wrapping_add(1));
    for i in start_context..end_context {
        if !(*trace.index(i)).eq(ref_trace.index(i)) {
            print_str(print_str(outs, c"Mismatch at line ".p()).shl_usize(i + 1), c"\n".p());
            print_str(outs, c"  Reference: ".p());
            rt::known(print_entry)(ref_trace.index(i).raw(), native_module.raw(), outs.raw());
            print_str(outs, c"\n  Actual:    ".p());
            rt::known(print_entry)(trace.index(i).raw(), native_module.raw(), outs.raw());
            print_str(outs, c"\n".p());
        } else {
            print_str(print_str(outs, c"Match    at line ".p()).shl_usize(i + 1), c": ".p());
            rt::known(print_entry)(trace.index(i).raw(), native_module.raw(), outs.raw());
            print_str(outs, c"\n".p());
        }
    }
    // Print the rest of mismatches.
    let last_printed_idx_in_context = end_context.wrapping_sub(1);
    let mismatches_to_print = mismatch_indices.size().min(MAX_TRACES_TO_PRINT);
    for i in 1..mismatches_to_print {
        let current_mismatch_idx = *mismatch_indices.index_mut(i);
        // Skip if this mismatch was already shown in the initial context.
        if current_mismatch_idx <= last_printed_idx_in_context {
            continue;
        }
        // If there's a gap between this mismatch and the previous one, print
        // "[...]".
        if current_mismatch_idx > (*mismatch_indices.index_mut(i - 1)).wrapping_add(1) {
            print_str(outs, c"[...]\n".p());
        }
        print_str(print_str(outs, c"Mismatch at line ".p()).shl_usize(current_mismatch_idx.wrapping_add(1)), c"\n".p());
        print_str(outs, c"  Reference: ".p());
        rt::known(print_entry)(ref_trace.index(current_mismatch_idx).raw(), native_module.raw(), outs.raw());
        print_str(outs, c"\n  Actual:    ".p());
        rt::known(print_entry)(trace.index(current_mismatch_idx).raw(), native_module.raw(), outs.raw());
        print_str(outs, c"\n".p());
    }
    if mismatch_indices.size() > MAX_TRACES_TO_PRINT {
        print_str(
            print_str(outs, c"[... ".p()).shl_usize(mismatch_indices.size().wrapping_sub(MAX_TRACES_TO_PRINT)),
            c" more mismatches not shown]\n".p(),
        );
    }
}

pub const MAX_TRACES_TO_PRINT: usize = 50;

pub const FIRST_MISMATCH_CONTEXT_SIZE: usize = 10;

pub unsafe fn compare_and_print_memory_traces(
    memory_trace: Ptr<MemoryTrace>,
    ref_memory_trace: Ptr<MemoryTrace>,
    native_module: Ptr<NativeModule>,
    outs: Ptr<ostream>,
) {
    compare_and_print_traces_memory_trace_entry(
        memory_trace,
        ref_memory_trace,
        native_module,
        outs,
        Some(print_memory_trace_string_plain),
    );
}

pub unsafe fn compare_and_print_global_traces(
    global_trace: Ptr<GlobalTrace>,
    ref_global_trace: Ptr<GlobalTrace>,
    native_module: Ptr<NativeModule>,
    outs: Ptr<ostream>,
) {
    compare_and_print_traces_global_trace_entry(
        global_trace,
        ref_global_trace,
        native_module,
        outs,
        Some(print_global_trace_string_plain),
    );
}

pub unsafe fn compile_time_imports_for_fuzzing(ret: Ptr<CompileTimeImports>) {
    *ret.m() = CompileTimeImports::new();
    let _result = rt::guard(ret);
    (*ret).add(CompileTimeImport::JsString);
    (*ret).add(CompileTimeImport::TextDecoder);
    (*ret).add(CompileTimeImport::TextEncoder);
    core::mem::forget(_result);
}

/// Compile a baseline module. We pass a pointer to a max step counter and a
/// nondeterminsm flag that are updated during execution by Liftoff.
pub unsafe fn compile_reference_module(
    isolate: Ptr<Isolate>,
    wire_bytes: Vector<u8>,
    max_steps: Ptr<i32>,
) -> MaybeDirectHandle<WasmModuleObject> {
    // Create the native module.
    rt::scoped!(shared_ptr<NativeModule>, native_module = <shared_ptr<NativeModule>>::new());
    let no_verify_functions = false;
    let enabled_features = WasmEnabledFeatures::from_isolate(isolate);
    let mut detected_features = WasmDetectedFeatures::new();
    rt::object!(
        Result<shared_ptr<WasmModule>>,
        module_res = decode_wasm_module(enabled_features, wire_bytes, no_verify_functions, detected_features.p())
    );
    check!(module_res.ok(), c"module_res.ok()");
    rt::scoped!(shared_ptr<WasmModule>, module = shared_ptr::new_move(module_res.value_move()));
    rt::check!(!eq_value_ptrrtcvoid(module, Ptr::null()), v8_fatal, c"(module) != nullptr");
    rt::object!(CompileTimeImports, compile_imports = compile_time_imports_for_fuzzing());
    rt::object!(
        WasmError,
        imports_error =
            validate_and_set_builtin_imports(module.get(), wire_bytes, compile_imports, detected_features.p())
    );
    // The module was compiled before.
    rt::check!(!imports_error.has_error(), v8_fatal, c"!imports_error.has_error()");
    let code_size_estimate = WasmCodeManager::estimate_native_module_code_size(module.get());
    {
        rt::temp!(t, CompileTimeImports);
        rt::scoped!(
            shared_ptr<NativeModule>,
            t_2 = get_wasm_engine().new_native_module(
                isolate,
                enabled_features,
                detected_features,
                {
                    compile_time_imports_for_fuzzing(t.p());
                    t.live()
                },
                shared_ptr::from_shared_ptr_copy_2(module),
                code_size_estimate
            )
        );
        native_module.assign_move(t_2.p());
    }
    {
        rt::temp!(t, UniqueArray<u8>);
        rt::temp!(t_2, UniqueArray<u8>);
        native_module.set_wire_bytes({
            unique_copy_of(t.p(), wire_bytes);
            t_2.p().construct_2(t.live());
            t_2.live()
        });
    }
    // The value is -3 so that it is different than the compilation ID of actual
    // compilations, different than the sentinel value of the CompilationState
    // (-1) and the value used by native module deserialization (-2).
    let dummy_fuzzing_compilation_id: i32 = -3;
    native_module.compilation_state().set_compilation_id(dummy_fuzzing_compilation_id);
    initialize_compilation_for_testing(native_module.get());
    // Compile all functions with Liftoff.
    // This can fail on missing CPU features.
    if !compile_all_functions_for_reference_execution(native_module.get(), max_steps) {
        return MaybeDirectHandle::new();
    }
    // Create the module object.
    let script = get_wasm_engine().get_or_create_script(isolate, native_module.p(), *NO_SOURCE_URL.p());
    TypeCanonicalizer::prepare_for_canonical_type_id(
        isolate,
        module.max_canonical_type_index(),
        SharedFlag::from_copy(module.has_shared_part),
    );
    MaybeDirectHandle::from_direct_handle(WasmModuleObject::make(isolate, script, MaybeDirectHandle::new()))
}

/// Create the module object.
pub static NO_SOURCE_URL: rt::Const<string_view> = rt::Const::new(rt::zeroed());

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExecutionResult {
    pub instance: DirectHandle<WasmInstanceObject>,
    pub exception: UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>,
    pub result: i32,
    pub should_execute_non_reference: bool,
}

impl ExecutionResult {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self {
            instance: other.instance,
            exception: UniquePtrArray::new_move(other.exception.p()),
            result: other.result,
            should_execute_non_reference: other.should_execute_non_reference,
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.exception.destroy(); }
}

rt::forward!(ExecutionResult as NewWithZone<Ptr<ExecutionResult>, false, (), (), (), false>: new(other: Ptr<ExecutionResult>) -> Self = Self::new_move);

impl rt::Destroy for ExecutionResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExecutionResult) { ExecutionResult::destroy(&*this) }
}

pub unsafe fn execute_reference_run(
    isolate: Ptr<Isolate>,
    wire_bytes: Vector<u8>,
    exported_main_function_index: i32,
    max_executed_instructions: i32,
) -> ExecutionResult {
    // The reference module uses a special compilation mode of Liftoff for
    // termination detection, and that would be undone by flushing that code.
    rt::object!(no_liftoff_code_flushing = FlagScope::<bool>::construct(V8_FLAGS.p().flush_liftoff_code.p(), false));
    let mut max_steps = max_executed_instructions;
    rt::object!(reference_module_zone = Zone::construct(isolate.allocator(), c"wasm reference module".p()));
    let mut module_ref = <DirectHandle<WasmModuleObject>>::new();
    if !compile_reference_module(isolate, wire_bytes, max_steps.p()).to_handle(module_ref.p()) {
        return ExecutionResult {
            instance: DirectHandle::new(),
            exception: UniquePtrArray::new(),
            result: -1,
            should_execute_non_reference: false,
        };
    }
    let mut instance_ref = <DirectHandle<WasmInstanceObject>>::new();
    // Before execution, there should be no dangling nondeterminism registered on
    // the engine, no pending exception, and no termination request.
    // DCHECK(!WasmEngine::had_nondeterminism());
    rt::dcheck!(!isolate.has_exception());
    rt::dcheck!(!isolate.stack_guard().check_terminate_execution());
    // Try to instantiate the reference instance, return if it fails.
    {
        rt::scoped!(ErrorThrower, thrower = ErrorThrower::new(isolate, c"ExecuteAgainstReference".p()));
        if !get_wasm_engine()
            .sync_instantiate(
                isolate,
                thrower.p(),
                module_ref,
                /* no imports */ MaybeDirectHandle::<JSReceiver>::new(),
                MaybeDirectHandle::new(),
            )
            .to_handle(instance_ref.p())
        {
            isolate.clear_exception();
            thrower.reset(); // Ignore errors.
            return ExecutionResult {
                instance: DirectHandle::new(),
                exception: UniquePtrArray::new(),
                result: -1,
                should_execute_non_reference: false,
            };
        }
    }
    // Get the "main" exported function. We checked before that this exists.
    let mut main_function = <DirectHandle<WasmExportedFunction>>::new();
    check!(
        get_exported_function(isolate, instance_ref, c"main".p()).to_handle(main_function.p()),
        c"testing::GetExportedFunction(isolate, instance_ref, \"main\") .ToHandle(&main_function)"
    );
    let mut oom_callback_data =
        OomCallbackData { isolate, max_steps: max_steps.p(), heap_limit_reached: false, initial_limit: 0 };
    let heap_limit_callback = ExecuteReferenceRunClosure { _empty: 0 };
    isolate.heap_mut().add_near_heap_limit_callback(heap_limit_callback.to_fn(), oom_callback_data.p().cast());
    let func_data = main_function.shared().wasm_exported_function_data();
    // DCHECK_EQ(exported_main_function_index, func_data->function_index());
    let sig = func_data.instance_data().module().functions.index(func_data.function_index() as usize).sig;
    rt::object!(DirectHandleVector<Object, Handle<Object>>, compiled_args = make_default_arguments(isolate, sig));
    rt::scoped!(
        UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>,
        exception = UniquePtrArray::<DefaultDeleteArray<[i8; 0]>, i8>::new()
    );
    let result_ref = call_wasm_function_for_testing(
        isolate,
        instance_ref,
        c"main".p(),
        vector_of(compiled_args).to_vector(),
        exception.p(),
    );
    let mut execute = true;
    // Reached max steps, do not try to execute the test module as it might
    // never terminate.
    if max_steps < 0 {
        execute = false;
    }
    // If there is nondeterminism, we cannot guarantee the behavior of the test
    // module, and in particular it may not terminate.
    if WasmEngine::clear_nondeterminism() {
        execute = false;
    }
    // Similar to max steps reached, also discard modules that need too much
    // memory.
    isolate.heap_mut().remove_near_heap_limit_callback(heap_limit_callback.to_fn(), oom_callback_data.initial_limit);
    if oom_callback_data.heap_limit_reached {
        execute = false;
        isolate.stack_guard().clear_terminate_execution();
    }
    if exception.to_bool() {
        if strcmp(exception.get().raw(), c"RangeError: Maximum call stack size exceeded".as_ptr()) == 0 {
            // There was a stack overflow, which may happen nondeterministically. We
            // cannot guarantee the behavior of the test module, and in particular it
            // may not terminate.
            execute = false;
        }
    }
    if !execute {
        // Before discarding the module, see if Turbofan runs into any DCHECKs.
        tier_up_all_for_testing(isolate, instance_ref.trusted_data(IsolateForSandbox::from_isolate(isolate)));
        return ExecutionResult {
            instance: DirectHandle::new(),
            exception: UniquePtrArray::new(),
            result: -1,
            should_execute_non_reference: false,
        };
    }
    ExecutionResult {
        instance: instance_ref,
        exception: UniquePtrArray::new_move(exception.p()),
        result: result_ref,
        should_execute_non_reference: true,
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OomCallbackData {
    pub isolate: Ptr<Isolate>,
    pub max_steps: Ptr<i32>,
    pub heap_limit_reached: bool,
    pub initial_limit: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExecuteReferenceRunClosure {
    pub _empty: u8,
}

impl ExecuteReferenceRunClosure {
    #[inline]
    pub unsafe fn __invoke(raw_data: Ptr<rt::c_void>, current_limit: usize, initial_limit: usize) -> usize {
        rt::zeroed!(Self).call(raw_data, current_limit, initial_limit)
    }

    pub unsafe fn __invoke_plain(p0: *mut rt::c_void, p1: usize, p2: usize) -> usize {
        Self::__invoke(Ptr::new(p0), p1, p2)
    }

    #[inline]
    pub unsafe fn to_fn(&self) -> Option<unsafe fn(*mut rt::c_void, usize, usize) -> usize> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(&self, raw_data: Ptr<rt::c_void>, current_limit: usize, initial_limit: usize) -> usize {
        let data = raw_data.cast::<OomCallbackData>();
        if data.heap_limit_reached {
            return initial_limit;
        }
        data.m().heap_limit_reached = true;
        data.m().initial_limit = initial_limit;
        // We can not throw an exception directly at this point, so we try to stop
        // execution as soon as possible by
        // 1) requesting termination (on the next stack check, or checked in runtime
        //    functions), and
        // 2) resetting max_steps to 0, which will make the reference run stop on
        //    the next instruction.
        data.isolate.stack_guard().request_terminate_execution();
        *data.max_steps.m() = 0;
        // Return a generously raised limit to maximize the chance to finish
        // executing until one of the two conditions created above is detected.
        initial_limit.wrapping_mul(4)
    }
}

/// This function instantiates and runs the module for the actual, non-reference
/// run.
pub unsafe fn execute_non_reference_run(
    ret: Ptr<OptionalExecutionResult>,
    isolate: Ptr<Isolate>,
    module: Ptr<WasmModule>,
    module_object: DirectHandle<WasmModuleObject>,
    exported_main: i32,
) {
    let mut instance = <DirectHandle<WasmInstanceObject>>::new();
    {
        rt::scoped!(ErrorThrower, thrower = ErrorThrower::new(isolate, c"ExecuteNonReferenceRun".p()));
        if !get_wasm_engine()
            .sync_instantiate(
                isolate,
                thrower.p(),
                module_object,
                /* no imports */ MaybeDirectHandle::<JSReceiver>::new(),
                MaybeDirectHandle::new(),
            )
            .to_handle(instance.p())
        {
            check!(thrower.error(), c"thrower.error()");
            // The only reason to fail this instantiation should be OOM, because
            // there is a previous instantiation in the reference run.
            if !strstr_str(thrower.error_msg(), c"Out of memory".p()).is_null() {
                // The initial memory size might be too large for instantiation
                // (especially on 32 bit systems), therefore do not treat it as a fuzzer
                // failure.
                *ret.m() = OptionalExecutionResult::new();
                return;
            }
            fatal!(c"Instantiation failed unexpectedly: %s".p(), thrower.error_msg());
        }
        check!(!thrower.error(), c"!thrower.error()");
    }
    rt::scoped!(
        UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>,
        exception = UniquePtrArray::<DefaultDeleteArray<[i8; 0]>, i8>::new()
    );
    let sig = module.functions.index(exported_main as usize).sig;
    rt::object!(DirectHandleVector<Object, Handle<Object>>, compiled_args = make_default_arguments(isolate, sig));
    let result = call_wasm_function_for_testing(
        isolate,
        instance,
        c"main".p(),
        vector_of(compiled_args).to_vector(),
        exception.p(),
    );
    if exception.to_bool() {
        if strcmp(exception.get().raw(), c"RangeError: Maximum call stack size exceeded".as_ptr()) == 0 {
            // There was a stack overflow. The reference run didn't have one,
            // otherwise we wouldn't have gotten here; but we have seen cases where
            // TF stack frames are slightly larger and optimized code hence
            // runs into a stack overflow where unoptimized code didn't.
            // Just ignore this, it's not a bug.
            *ret.m() = OptionalExecutionResult::new();
            return;
        }
    }
    *ret.m() = {
        OptionalExecutionResult::from_value(Ptr::to(
            &mut rt::scoped(ExecutionResult {
                instance,
                exception: UniquePtrArray::new_move(exception.p()),
                result,
                should_execute_non_reference: false,
            })
            .0,
        ))
    };
}

pub unsafe fn find_exported_main_function(module: Ptr<WasmModule>, wire_bytes: Vector<u8>) -> i32 {
    for exp in rt::each(module.export_table.begin().__i, module.export_table.end().__i) {
        if exp.kind != EXTERNAL_FUNCTION {
            continue;
        }
        let name = string_view::with_value(
            wire_bytes.begin().offset(exp.name.offset() as isize).cast(),
            exp.name.length() as usize,
        );
        if !eq(name, string_view::of(c"main")) {
            continue;
        }
        return exp.index as i32;
    }
    -1
}

pub unsafe fn globals_match(
    isolate: Ptr<Isolate>,
    module: Ptr<WasmModule>,
    instance_data: Tagged<WasmTrustedInstanceData>,
    ref_instance_data: Tagged<WasmTrustedInstanceData>,
    print_difference: bool,
) -> bool {
    let globals_count = module.globals.size();
    let mut global_mismatches: i32 = 0;
    for i in 0..globals_count {
        let global = module.globals.index(i);
        let value = instance_data.get_global_value(isolate, global);
        let ref_value = ref_instance_data.get_global_value(isolate, global);
        if !values_equivalent(value.p(), ref_value.p(), isolate) {
            if print_difference {
                rt::object!(ss = ostringstream::construct());
                print_str(
                    print_str(ss.cast(), c"Error: Global variables at index ".p()).shl_usize(i),
                    c" have different values!\n".p(),
                );
                print_str(ss.cast(), c"  - Reference: ".p());
                print_value(ss.cast(), ref_value.p());
                print_str(ss.cast(), c"\n  - Actual:    ".p());
                print_value(ss.cast(), value.p());
                rt::object!(string, t = ss.str());
                OS::print_error(c"%s\n".p(), rt::va!(t.c_str()));
            }
            global_mismatches = global_mismatches.wrapping_add(1);
        }
    }
    global_mismatches == 0
}

/// Compares two memory regions efficiently by skipping non-resident pages.
/// Processes memory in batches to minimize metadata overhead.
pub unsafe fn sparse_memory_equal(addr1: Ptr<u8>, addr2: Ptr<u8>, total_length: usize) -> bool {
    if total_length == 0 {
        return true;
    }
    let page_size = commit_page_size();
    const { assert!(MAX_MEMORY64_SIZE <= 16 * GB as usize) };
    rt::dcheck!(MAX_MEMORY64_SIZE >= total_length);
    let total_pages: usize = rt::div(total_length, page_size);
    rt::dcheck!(total_length == total_pages.wrapping_mul(page_size));
    // Process in fixed-size stack-allocated batches (32 KB on Windows, 2 KB on
    // POSIX) to avoid large heap allocations when near the OS commit limit.
    let batch_pages: usize = 1024;
    rt::local!(storage, array<u8, 2048>);
    let mut page_offset: usize = 0;
    while page_offset < total_pages {
        {
            let batch_pages_2 = batch_pages.min(total_pages.wrapping_sub(page_offset));
            let batch_addr1 = addr1.add(page_offset.wrapping_mul(page_size));
            let batch_addr2 = addr2.add(page_offset.wrapping_mul(page_size));
            let vec1 = storage.data_mut();
            let vec2 = storage.data_mut().add(batch_pages_2);
            let batch_byte_length = batch_pages_2.wrapping_mul(page_size);
            if mincore(batch_addr1.raw() as *mut rt::c_void, batch_byte_length, vec1.raw()) != 0
                || mincore(batch_addr2.raw() as *mut rt::c_void, batch_byte_length, vec2.raw()) != 0
            {
                fatal!(c"mincore failed: %s".p(), Ptr::new(strerror(*__errno_location())));
            }
            let is_resident = |val: u8| (val & 1) != 0;
            for i in 0..batch_pages_2 {
                let p1_res: bool = is_resident(*vec1.add(i));
                let p2_res: bool = is_resident(*vec2.add(i));
                // Compare pages if at least one is resident.
                if !p1_res && !p2_res {
                    continue;
                }
                if rt::memcmp(
                    batch_addr1.add(i.wrapping_mul(page_size)).cast::<rt::c_void>(),
                    batch_addr2.add(i.wrapping_mul(page_size)).cast::<rt::c_void>(),
                    page_size,
                ) != 0
                {
                    return false;
                }
            }
        }
        page_offset = page_offset.wrapping_add(batch_pages);
    }
    true
}

pub unsafe fn memories_match(
    isolate: Ptr<Isolate>,
    module: Ptr<WasmModule>,
    instance_data: Tagged<WasmTrustedInstanceData>,
    ref_instance_data: Tagged<WasmTrustedInstanceData>,
    print_difference: bool,
) -> bool {
    let mut memory_mismatches: i32 = 0;
    let memories_count = module.memories.size();
    for i in 0..memories_count {
        let memory_index = module.memories.index(i).index as i32;
        let memory = instance_data.memory_object(memory_index);
        let ref_memory = ref_instance_data.memory_object(memory_index);
        rt::scoped!(CppGCManagedPtr<BackingStore>, store = memory.backing_store());
        rt::scoped!(CppGCManagedPtr<BackingStore>, ref_store = ref_memory.backing_store());
        let memory_size = store.arrow_mut().byte_length(MEMORY_ORDER_RELAXED);
        let ref_memory_size = ref_store.arrow_mut().byte_length(MEMORY_ORDER_RELAXED);
        if ref_memory_size != memory_size {
            memory_mismatches = memory_mismatches.wrapping_add(1);
            if print_difference {
                rt::object!(ss = ostringstream::construct());
                print_str(
                    print_str(ss.cast(), c"Error: Memories at index ".p()).shl_usize(i),
                    c" have different sizes!\n".p(),
                );
                print_str(print_str(ss.cast(), c"  - Reference: ".p()).shl_usize(ref_memory_size), c" bytes\n;".p());
                print_str(print_str(ss.cast(), c"  - Actual:    ".p()).shl_usize(memory_size), c" bytes".p())
                    .shl(Some(endl_plain));
                rt::object!(string, t = ss.str());
                OS::print_error(c"%s".p(), rt::va!(t.c_str()));
            }
            continue;
        }
        let data = store.arrow_mut().buffer_start().cast::<u8>();
        let ref_data = ref_store.arrow_mut().buffer_start().cast::<u8>();
        let memory_equal = sparse_memory_equal(ref_data, data, memory_size);
        if memory_equal {
            continue;
        }
        memory_mismatches = memory_mismatches.wrapping_add(1);
        if !print_difference {
            continue;
        }
        let block_size: i32 = 16;
        let print_mem_block = move |os: Ptr<ostream>, buffer: Ptr<u8>| {
            for k in 0..block_size as usize {
                print_str(
                    iomanip::print_i8(print___iom_t6(os, setw(2)), setfill(b'0' as i8)).shl_u32(*buffer.add(k) as u32),
                    c" ".p(),
                );
                if (k + 1) % 4 == 0 {
                    print_str(os, c" ".p());
                }
            }
        };
        if memory_size != 0 {
            check_not_null!(data, c"(data) != nullptr");
            check_not_null!(ref_data, c"(ref_data) != nullptr");
            let mut j: usize = 0;
            while j < memory_size {
                if rt::memcmp(
                    ref_data.add(j).cast::<rt::c_void>(),
                    data.add(j).cast::<rt::c_void>(),
                    block_size as usize,
                ) != 0
                {
                    rt::object!(ss = ostringstream::construct());
                    print_str(
                        print_str(
                            print_str(
                                print_str(
                                    print_str(ss.cast(), c"Error: Memory difference found in range 0x".p())
                                        .shl_2(Some(hex_plain))
                                        .shl_usize(j),
                                    c"-0x".p(),
                                )
                                .shl_usize(j.wrapping_add(block_size as usize)),
                                c" (".p(),
                            )
                            .shl_2(Some(dec_plain))
                            .shl_usize(j),
                            c"-".p(),
                        )
                        .shl_usize(j.wrapping_add(block_size as usize)),
                        c")!\n".p(),
                    )
                    .shl_2(Some(hex_plain));
                    print_str(ss.cast(), c"  - Reference: ".p());
                    print_mem_block(ss.cast(), ref_data.add(j));
                    print_str(ss.cast(), c"\n  - Actual:    ".p());
                    print_mem_block(ss.cast(), data.add(j));
                    ss.cast::<ostream>().shl_2(Some(dec_plain));
                    print_str(ss.cast(), c"\n               ".p());
                    for k in 0..block_size as usize {
                        if *ref_data.add(j.wrapping_add(k)) != *data.add(j.wrapping_add(k)) {
                            print_str(ss.cast(), c"^^ ".p());
                        } else {
                            print_str(ss.cast(), c"   ".p());
                        }
                        if (k + 1) % 4 == 0 {
                            print_str(ss.cast(), c" ".p());
                        }
                    }
                    rt::object!(string, t = ss.str());
                    OS::print_error(c"%s\n".p(), rt::va!(t.c_str()));
                }
                j = j.wrapping_add(block_size as usize);
            }
        }
    }
    memory_mismatches == 0
}

pub unsafe fn tables_match(
    isolate: Ptr<Isolate>,
    module: Ptr<WasmModule>,
    instance_data: Tagged<WasmTrustedInstanceData>,
    ref_instance_data: Tagged<WasmTrustedInstanceData>,
    print_difference: bool,
) -> bool {
    let tables_count = module.tables.size();
    let tables = instance_data.tables();
    let ref_tables = ref_instance_data.tables();
    let mut table_mismatches: i32 = 0;
    for i in 0..tables_count {
        let table_index = i as i32;
        let table = cast::<WasmTableObject, Object, _, Tagged<WasmTableObject>>(tables.get(table_index as u32));
        let ref_table = cast::<WasmTableObject, Object, _, Tagged<WasmTableObject>>(ref_tables.get(table_index as u32));
        let length = table.current_length();
        let ref_length = ref_table.current_length();
        if ref_length != length {
            table_mismatches = table_mismatches.wrapping_add(1);
            if print_difference {
                rt::object!(ss = ostringstream::construct());
                print_str(
                    print_str(ss.cast(), c"Error: Tables at index ".p()).shl_usize(i),
                    c" have different lengths!\n".p(),
                );
                print_str(print_str(ss.cast(), c"  - Reference: ".p()).shl_i32(ref_length), c"\n".p());
                print_str(ss.cast(), c"  - Actual:    ".p()).shl_i32(length).shl(Some(endl_plain));
                rt::object!(string, t = ss.str());
                OS::print_error(c"%s".p(), rt::va!(t.c_str()));
            }
            continue;
        }
        let table_entries = table.entries();
        let ref_table_entries = ref_table.entries();
        for j in 0..length {
            // TODO(clemensb): Avoid handle allocation.
            let entry =
                DirectHandle::<Object, Handle<Object>>::with_object_object(table_entries.get(j as u32), isolate);
            let ref_entry =
                DirectHandle::<Object, Handle<Object>>::with_object_object(ref_table_entries.get(j as u32), isolate);
            // TODO(clemensb): Avoid putting Tuple2 in WasmValue.
            rt::local!(value = WasmValue::construct_with_ref(entry, table.canonical_type(module)));
            rt::local!(ref_value = WasmValue::construct_with_ref(ref_entry, ref_table.canonical_type(module)));
            // Tuple2 is used as placeholder in tables (see
            // `WasmTableObject::set_function_table_placeholder`). They reference the
            // instance and the function index; just check the stored function index.
            if !is_wasm_null(entry.deref_object()) && is_tuple2(entry.deref_object()) {
                if !is_wasm_null(ref_entry.deref_object())
                    && is_tuple2(ref_entry.deref_object())
                    && cast::<Tuple2, Object, _, Tagged<Tuple2>>(entry.deref_object()).value2().eq(cast::<
                        Tuple2,
                        Object,
                        _,
                        Tagged<Tuple2>,
                    >(
                        ref_entry.deref_object(),
                    )
                    .value2()
                    .base)
                {
                    continue;
                }
            } else if values_equivalent(value, ref_value, isolate) {
                continue;
            }
            table_mismatches = table_mismatches.wrapping_add(1);
            if print_difference {
                rt::object!(ss = ostringstream::construct());
                print_str(
                    print_str(
                        print_str(ss.cast(), c"Error: Table entries at index ".p()).shl_i32(j),
                        c" of table ".p(),
                    )
                    .shl_usize(i),
                    c" have different values!\n".p(),
                );
                print_str(ss.cast(), c"  - Reference: ".p());
                print_value(ss.cast(), ref_value);
                print_str(ss.cast(), c"\n  - Actual:    ".p());
                print_value(ss.cast(), value);
                rt::object!(string, t = ss.str());
                OS::print_error(c"%s\n".p(), rt::va!(t.c_str()));
            }
        }
    }
    table_mismatches == 0
}

// First creates a reference module fully compiled with Liftoff, with
// instrumentation to stop after a given number of steps and to record any
// nondeterminism while executing. If execution finishes within {max_steps},
// {module_object} is instantiated, its "main" function is executed, and the
// result is compared against the reference execution. If non-determinism was
// detected during the reference execution, the result is allowed to differ.

/// Returns 0 or -1, see {WasmExecutionFuzzer::fuzz_wasm_module}.
pub unsafe fn execute_against_reference(
    isolate: Ptr<Isolate>,
    module_object: DirectHandle<WasmModuleObject>,
    max_executed_instructions: i32,
) -> i32 {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    rt::scoped!(CppGCManagedPtr<NativeModule>, native_module = module_object.native_module());
    let module = native_module.arrow_mut().module();
    let wire_bytes = native_module.arrow_mut().wire_bytes();
    let exported_main = find_exported_main_function(module, wire_bytes);
    if exported_main < 0 {
        return -1;
    }
    // We do not instantiate the module if there is a start function, because a
    // start function can contain an infinite loop which we cannot handle.
    if module.start_function_index >= 0 {
        return -1;
    }
    rt::scoped!(
        ExecutionResult,
        ref_result = execute_reference_run(isolate, wire_bytes, exported_main, max_executed_instructions)
    );
    if !ref_result.should_execute_non_reference {
        return -1;
    }
    rt::object!(
        OptionalExecutionResult,
        result_opt = execute_non_reference_run(isolate, module, module_object, exported_main)
    );
    if !result_opt.to_bool() {
        // The execution of non-reference run can fail if it runs OOM during
        // instantiation or overflows the stack.
        return -1;
    }
    let result = (*result_opt).deref_mut();
    // Also the second run can hit nondeterminism which was not hit before (when
    // growing memory). In that case, do not compare results.
    // TODO(384781857): Due to nondeterminism, the second run could even not
    // terminate. If this happens often enough we should do something about this.
    if WasmEngine::clear_nondeterminism() {
        return -1;
    }
    if !eq_unique_ptr_i8(ref_result.exception, Ptr::null()) != !eq_unique_ptr_i8(result.exception, Ptr::null())
        || (ref_result.exception.to_bool()
            && strcmp(ref_result.exception.get().raw(), result.exception.get().raw()) != 0)
    {
        v8_fatal(
            c"Exception mismatch! Expected: <%s>; got: <%s>".p(),
            rt::va!(
                if ref_result.exception.to_bool() { ref_result.exception.get() } else { c"<no exception>".p() },
                if result.exception.to_bool() { result.exception.get() } else { c"<no exception>".p() }
            ),
        );
    }
    if !result.exception.to_bool() {
        check_eq!(ref_result.result, result.result, c"ref_result.result == result.result");
    }
    let instance_data = result.instance.trusted_data(IsolateForSandbox::from_isolate(isolate));
    let ref_instance_data = ref_result.instance.trusted_data(IsolateForSandbox::from_isolate(isolate));
    let globals_match = self::globals_match(isolate, module, instance_data, ref_instance_data, true);
    let memories_match = self::memories_match(isolate, module, instance_data, ref_instance_data, true);
    let tables_match = self::tables_match(isolate, module, instance_data, ref_instance_data, true);
    if globals_match && memories_match && tables_match {
        return 0;
    }
    if !tables_match && (globals_match && memories_match) {
        fatal!(c"\nMismatch detected in tables! Tracing for tables is not implemented yet.");
    }
    OS::print_error(
        c"\nMismatch detected in global variables, memories or tables - rerunning with tracing enabled.\n".p(),
        rt::va!(),
    );
    let should_trace_globals = !globals_match;
    let should_trace_memory = !memories_match;
    // Disable module cache so that the module is actually recompiled and the
    // runtime calls for tracing are generated.
    rt::object!(
        no_native_module_cache = FlagScope::<bool>::construct(V8_FLAGS.p().wasm_native_module_cache.p(), false)
    );
    rt::object!(
        trace_globals_scope = FlagScope::<bool>::construct(V8_FLAGS.p().trace_wasm_globals.p(), should_trace_globals)
    );
    rt::object!(
        trace_memory_scope = FlagScope::<bool>::construct(V8_FLAGS.p().trace_wasm_memory.p(), should_trace_memory)
    );
    let traces = get_wasm_traces_for_testing();
    // This flag makes sure the runtime functions store the traces instead of
    // printing them to stdout.
    traces.m().should_store_trace = true;
    if isolate.has_exception() {
        isolate.clear_exception();
    }
    if WasmEngine::clear_nondeterminism() {
        return -1;
    }
    rt::scoped!(
        ExecutionResult,
        ref_result_traced = execute_reference_run(isolate, wire_bytes, exported_main, max_executed_instructions)
    );
    check!(ref_result_traced.should_execute_non_reference, c"ref_result_traced.should_execute_non_reference");
    // Copy the traces from the reference run to preserve them.
    rt::scoped!(MemoryTrace, ref_memory_trace = MemoryTrace::new_move(traces.memory_trace.p()));
    rt::scoped!(GlobalTrace, ref_global_trace = GlobalTrace::new_move(traces.global_trace.p()));
    // Reset the vectors to store the traces for the actual run.
    traces.memory_trace.clear();
    traces.global_trace.clear();
    let module_object_traced: DirectHandle<WasmModuleObject>;
    {
        rt::scoped!(
            ErrorThrower,
            thrower = ErrorThrower::new(isolate, c"ExecuteAgainstReference (traced compile)".p())
        );
        let enabled_features = WasmEnabledFeatures::from_isolate(isolate);
        let maybe_module: MaybeDirectHandle<WasmModuleObject> = {
            rt::temp!(t, CompileTimeImports);
            rt::temp!(t_3, UniqueArray<u8>);
            rt::temp!(t_2, UniqueArray<u8>);
            get_wasm_engine().sync_compile(
                isolate,
                enabled_features,
                {
                    compile_time_imports_for_fuzzing(t.p());
                    t.live()
                },
                thrower.p(),
                {
                    unique_copy_of(t_3.p(), wire_bytes);
                    t_2.p().construct_2(t_3.live());
                    t_2.live()
                },
                string_view::new(),
                MaybeDirectHandle::new(),
            )
        };
        module_object_traced = maybe_module.to_handle_checked();
        check!(!thrower.error(), c"!thrower.error()");
    }
    rt::object!(
        OptionalExecutionResult,
        result_traced_opt = execute_non_reference_run(isolate, module, module_object_traced, exported_main)
    );
    rt::check!(result_traced_opt.to_bool(), v8_fatal, c"result_traced_opt");
    let result_traced = (*result_traced_opt).deref_mut();
    let instance_data_traced = result_traced.instance.trusted_data(IsolateForSandbox::from_isolate(isolate));
    let ref_instance_data_traced = ref_result_traced.instance.trusted_data(IsolateForSandbox::from_isolate(isolate));
    let globals_match_traced =
        self::globals_match(isolate, module, instance_data_traced, ref_instance_data_traced, false);
    let memories_match_traced =
        self::memories_match(isolate, module, instance_data_traced, ref_instance_data_traced, false);
    if globals_match_traced && memories_match_traced {
        fatal!(c"Mismatch disappeared when re-running with tracing enabled.");
    }
    rt::scoped!(MemoryTrace, memory_trace = MemoryTrace::new_move(traces.memory_trace.p()));
    rt::scoped!(GlobalTrace, global_trace = GlobalTrace::new_move(traces.global_trace.p()));
    if should_trace_memory {
        rt::object!(ss = ostringstream::construct());
        print_str(ss.cast(), c"\nMemory trace.\n".p());
        compare_and_print_memory_traces(memory_trace.p(), ref_memory_trace.p(), native_module.raw(), ss.cast());
        rt::object!(string, t = ss.str());
        OS::print_error(c"%s".p(), rt::va!(t.c_str()));
    }
    if should_trace_globals {
        rt::object!(ss = ostringstream::construct());
        print_str(ss.cast(), c"\nGlobal trace.\n".p());
        compare_and_print_global_traces(global_trace.p(), ref_global_trace.p(), native_module.raw(), ss.cast());
        rt::object!(string, t = ss.str());
        OS::print_error(c"%s".p(), rt::va!(t.c_str()));
    }
    if !tables_match {
        OS::print_error(c"\nTracing for tables is not implemented yet.".p(), rt::va!());
    }
    fatal!(c"Execution mismatch. Tracing has been printed.")
}

pub unsafe fn generate_test_case(isolate: Ptr<Isolate>, wire_bytes: ModuleWireBytes, compiles: bool) {
    rt::object!(os = StdoutStream::construct());
    generate_test_case_stdout_stream(
        os,
        isolate,
        wire_bytes,
        compiles,
        false,
        string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
    );
    os.cast::<ostream>().flush();
}

pub unsafe fn generate_test_case_stdout_stream(
    os: Ptr<StdoutStream>,
    isolate: Ptr<Isolate>,
    wire_bytes: ModuleWireBytes,
    compiles: bool,
    emit_call_main: bool,
    extra_flags: string_view,
) {
    // Libfuzzer sometimes runs a test twice (for detecting memory leaks), and in
    // this case we do not want multiple outputs by this function.
    // Similarly if we explicitly execute the same test multiple times (via
    // `-runs=N`).
    if AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::exchange(
        &*DID_OUTPUT_BEFORE.p(),
        true,
        MEMORY_ORDER_SEQ_CST,
    ) {
        return;
    }
    let verify_functions = false;
    let enabled_features = WasmEnabledFeatures::from_isolate(isolate);
    let mut unused_detected_features = WasmDetectedFeatures::new();
    rt::object!(
        Result<shared_ptr<WasmModule>>,
        module_res = decode_wasm_module(
            enabled_features,
            wire_bytes.module_bytes(),
            verify_functions,
            unused_detected_features.p()
        )
    );
    check_with_msg_2!(module_res.ok(), module_res.error().message().c_str());
    let module = module_res.value().get();
    check_not_null!(module, c"(module) != nullptr");
    rt::object!(allocator = AccountingAllocator::construct());
    rt::object!(zone = Zone::construct(allocator, c"constant expression zone".p()));
    rt::object!(out = MultiLineStringBuilder::construct());
    rt::object!(names = NamesProvider::construct(module, wire_bytes.module_bytes()));
    rt::object!(disassembler = MjsunitModuleDis::construct(out, module, names, wire_bytes, allocator, !compiles));
    disassembler.print_module(extra_flags, emit_call_main);
    let offsets = false; // Not supported by MjsunitModuleDis.
    out.write_to(os.cast(), offsets, Ptr::null());
}

/// Libfuzzer sometimes runs a test twice (for detecting memory leaks), and in
/// this case we do not want multiple outputs by this function.
/// Similarly if we explicitly execute the same test multiple times (via
/// `-runs=N`).
pub static DID_OUTPUT_BEFORE: rt::Global<AtomicBool> = rt::Global::zeroed();

pub static DUMMY_MODULE_WIRE_BYTES: rt::Global<[u8; 28]> = rt::Global::new([
    WASM_MAGIC as u8,
    (WASM_MAGIC >> 8) as u8,
    (WASM_MAGIC >> 16) as u8,
    (WASM_MAGIC >> 24) as u8,
    WASM_VERSION as u8,
    (WASM_VERSION >> 8) as u8,
    (WASM_VERSION >> 16) as u8,
    (WASM_VERSION >> 24) as u8,
    TYPE_SECTION_CODE as u8,
    18,
    2 & ((1 << 7) - 1),
    WASM_RECURSIVE_TYPE_GROUP_CODE,
    2 & ((1 << 7) - 1),
    WASM_ARRAY_TYPE_CODE,
    F32_CODE,
    1,
    WASM_SUBTYPE_CODE,
    0,
    WASM_STRUCT_TYPE_CODE,
    2 & ((1 << 7) - 1),
    I64_CODE,
    0,
    EXTERN_REF_CODE,
    0,
    WASM_FUNCTION_TYPE_CODE,
    0,
    1,
    I32_CODE,
]);

/// Validate a module containing a few wasm-gc types. This can be done to
/// prepulate the TypeCanonicalizer with a few canonical types, so that a
/// module-specific type index is more likely to be different from its canonical
/// type index.
pub unsafe fn add_dummy_types_to_type_canonicalizer(isolate: Ptr<Isolate>) {
    let type_count = get_type_canonicalizer().get_current_number_of_types();
    let is_valid: bool = {
        rt::temp!(t, CompileTimeImports);
        get_wasm_engine().sync_validate(
            isolate,
            WasmEnabledFeatures::new(),
            {
                compile_time_imports_for_fuzzing(t.p());
                t.live()
            },
            vector_of_2::<u8, 28>(DUMMY_MODULE_WIRE_BYTES.p()).to_vector(),
        )
    };
    check!(is_valid, c"is_valid");
    // As the types are reset on each run by the fuzzer, the validation should
    // have added new types to the TypeCanonicalizer.
    check_gt!(
        get_type_canonicalizer().get_current_number_of_types(),
        type_count,
        c"GetTypeCanonicalizer()->GetCurrentNumberOfTypes() > type_count"
    );
}

/// On the first call, enables all staged wasm features and experimental features
/// that are ready for fuzzing. All subsequent calls are no-ops. This avoids race
/// conditions with threads reading the flags. Fuzzers are executed in their own
/// process anyway, so this should not interfere with anything.
pub unsafe fn enable_experimental_wasm_features(isolate: Ptr<v8_isolate::Isolate>) {
    // Call the constructor exactly once (per process!). The compiler will
    // properly synchronize this.
    if ONE_TIME_ENABLE_EXPERIMENTAL_FEATURES_GUARD.begin() {
        *ONE_TIME_ENABLE_EXPERIMENTAL_FEATURES.p().m() = EnableExperimentalWasmFeatures::new(isolate);
        ONE_TIME_ENABLE_EXPERIMENTAL_FEATURES_GUARD.end();
    }
    // Ensure that within the same process we always pass the same isolate. You
    // would get surprising results otherwise.
    check_eq!(
        ONE_TIME_ENABLE_EXPERIMENTAL_FEATURES.isolate,
        isolate,
        c"one_time_enable_experimental_features.isolate == isolate"
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnableExperimentalWasmFeatures {
    pub isolate: Ptr<v8_isolate::Isolate>,
}

impl EnableExperimentalWasmFeatures {
    #[inline]
    pub unsafe fn new(isolate: Ptr<v8_isolate::Isolate>) -> Self {
        let this = Self { isolate };
        V8_FLAGS.wasm_stringref.set(true);
        V8_FLAGS.wasm_imported_strings_utf8.set(true);
        V8_FLAGS.wasm_acquire_release.set(true);
        V8_FLAGS.wasm_compact_imports.set(true);
        V8_FLAGS.wasm_custom_descriptors.set(true);
        V8_FLAGS.wasm_wide_arithmetic.set(true);
        // Enable non-staged experimental features or other experimental flags
        // that we also want to fuzz, e.g., new optimizations.
        // Note: If you add a Wasm feature here, you will also have to add the
        // respective flag(s) to the mjsunit/wasm/generate-random-module.js test,
        // otherwise that fails on an unsupported feature.
        // You may also want to add the flag(s) to the JS file header in
        // `print_module()` of `mjsunit-module-disassembler-impl.h`, to make bugs
        // easier to reproduce with generated mjsunit test cases.

        // The "pure Wasm" part of this proposal is considered ready for
        // fuzzing, the JS-related part (prototypes etc) not yet.
        V8_FLAGS.wasm_custom_descriptors.set(true);
        // Fuzz revectorization, which is otherwise still considered experimental.
        V8_FLAGS.wasm_revectorize.set(true);
        // Enforce implications from enabling features.
        FlagList::enforce_flag_implications();
        // Last, install any conditional features. Implications are handled
        // implicitly.
        isolate.install_conditional_features(isolate.get_current_context());
        this
    }
}

/// Call the constructor exactly once (per process!). The compiler will
/// properly synchronize this.
pub static ONE_TIME_ENABLE_EXPERIMENTAL_FEATURES: rt::Global<EnableExperimentalWasmFeatures> = rt::Global::zeroed();

pub static ONE_TIME_ENABLE_EXPERIMENTAL_FEATURES_GUARD: rt::StaticGuard = rt::StaticGuard::new();

/// Clear the type canonicalizer storage and re-add the dummy types.
pub unsafe fn reset_type_canonicalizer(isolate: Ptr<v8_isolate::Isolate>) {
    let i_isolate = isolate.cast::<Isolate>();
    // Make sure that there are no NativeModules left referencing the canonical
    // types. Collecting NativeModules can require two rounds of GC.
    let mut i: i32 = 0;
    while i < 2 && get_wasm_engine().native_module_count() != 0 {
        {
            // We need to invoke GC without stack, otherwise the native module may
            // survive.
            rt::object!(
                no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(i_isolate.heap_mut())
            );
            isolate.request_garbage_collection_for_testing(GarbageCollectionType::FullGarbageCollection);
        }
        i += 1;
    }
    get_type_canonicalizer().empty_storage_for_testing();
    TypeCanonicalizer::clear_wasm_canonical_types_for_testing(i_isolate);
    add_dummy_types_to_type_canonicalizer(i_isolate);
}

impl WasmExecutionFuzzer {
    /// The main entry point: Generate a module from the data, using
    /// `generate_module` defined below. Returns `-1` if the test case is not
    /// interesting for fuzzing; otherwise returns `0`.
    /// This should be returned to libfuzzer to indicate that the test case should
    /// not be added to the corpus (see
    /// https://llvm.org/docs/LibFuzzer.html#rejecting-unwanted-inputs).
    pub unsafe fn fuzz_wasm_module(&self, data: Vector<u8>, require_valid: bool) -> i32 {
        let support = FuzzerSupport::get();
        let isolate = support.get_isolate();
        // Strictly enforce the input size limit. Note that setting "max_len" on the
        // fuzzer target is not enough, since different fuzzers are used and not all
        // respect that limit.
        if data.size() > self.dyn_max_input_size() {
            return -1;
        }
        let i_isolate = isolate.cast::<Isolate>();
        let _isolate_scope = rt::scoped(IsolateScope::new(isolate));
        let _handle_scope = rt::scoped(v8_local_handle::HandleScope::new(isolate));
        rt::object!(context_scope = ContextScope::construct(support.get_context()));
        // We explicitly enable staged WebAssembly features here to increase fuzzer
        // coverage. For libfuzzer fuzzers it is not possible that the fuzzer enables
        // the flag by itself.
        enable_experimental_wasm_features(isolate);
        // Allow mixed old and new EH instructions in the same module for fuzzing, to
        // help us test the interaction between the two EH proposals without requiring
        // multiple modules.
        V8_FLAGS.wasm_allow_mixed_eh_for_testing.set(true);
        rt::object!(allocator = AccountingAllocator::construct());
        rt::object!(zone = Zone::construct(allocator, c"FuzzWasmModule".p()));
        // The first byte specifies which flags are set.
        let mut flags_byte = if data.empty() { 0i32 } else { *data.index(0) as i32 } as u8;
        if !data.empty() {
            data.add_assign(1);
        }
        // Enable Wasm type assertions half the time.
        let assert_types = (flags_byte & 1) != 0;
        flags_byte >>= 1;
        rt::object!(
            assert_types_scope = FlagScope::<bool>::construct(V8_FLAGS.p().wasm_assert_types.p(), assert_types)
        );
        // Enable rescheduling of operations in the Turboshaft graph half the time.
        let turbofan_random_rescheduling = (flags_byte & 1) != 0;
        flags_byte >>= 1;
        rt::object!(
            rescheduling_scope =
                FlagScope::<bool>::construct(V8_FLAGS.p().wasm_random_rescheduling.p(), turbofan_random_rescheduling)
        );
        // The next byte specifies some internal configuration, like which function
        // is compiled with which compiler.
        let mut configuration_byte = if data.empty() { 0i32 } else { *data.index(0) as i32 } as u8;
        if !data.empty() {
            data.add_assign(1);
        }
        // Derive the compiler configuration for the first four functions from the
        // configuration byte, to choose for each function between:
        // 0: TurboFan
        // 1: Liftoff
        // 2: Liftoff for debugging
        let mut tier_mask: u8 = 0;
        let mut debug_mask: u8 = 0;
        let mut i: i32 = 0;
        while i < 4 {
            let compiler_config = configuration_byte as i32 % 3;
            tier_mask |= ((compiler_config == 0) as i32).wrapping_shl(i as u32) as u8;
            debug_mask |= ((compiler_config == 2) as i32).wrapping_shl(i as u32) as u8;
            i += 1;
            configuration_byte /= 3;
        }
        configuration_byte = 0;
        // The purpose of setting the tier mask (which affects the initial
        // compilation of each function) is to deterministically test a combination
        // of Liftoff and Turbofan.
        rt::object!(
            tier_mask_scope =
                FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tier_mask_for_testing.p(), tier_mask as i32)
        );
        rt::object!(
            debug_mask_scope =
                FlagScope::<i32>::construct(V8_FLAGS.p().wasm_debug_mask_for_testing.p(), debug_mask as i32)
        );
        let mut buffer = ZoneBuffer::new(zone, ZoneBuffer::INITIAL_SIZE);
        if !self.generate_module(i_isolate, zone, data, buffer.p()) {
            return -1;
        }
        sync_compile_and_execute_against_reference(isolate, vector_of(buffer.p()).to_vector(), require_valid)
    }
}

pub unsafe fn sync_compile_and_execute_against_reference(
    isolate: Ptr<v8_isolate::Isolate>,
    wire_bytes: Vector<u8>,
    require_valid: bool,
) -> i32 {
    let i_isolate = isolate.cast::<Isolate>();
    // Clear recursive groups: The fuzzer creates random types in every run. These
    // are saved as recursive groups as part of the type canonicalizer, but types
    // from previous runs just waste memory.
    reset_type_canonicalizer(isolate);
    // Clear any exceptions from a prior run.
    if i_isolate.has_exception() {
        i_isolate.clear_exception();
    }
    rt::object!(try_catch = TryCatch::construct(isolate));
    let _scope = rt::scoped(HandleScope::new(i_isolate));
    let enabled_features = WasmEnabledFeatures::from_isolate(i_isolate);
    let valid: bool = {
        rt::temp!(t, CompileTimeImports);
        get_wasm_engine().sync_validate(
            i_isolate,
            enabled_features,
            {
                compile_time_imports_for_fuzzing(t.p());
                t.live()
            },
            wire_bytes,
        )
    };
    if V8_FLAGS.wasm_fuzzer_gen_test.to_value() {
        generate_test_case(i_isolate, ModuleWireBytes::new(wire_bytes), valid);
    }
    rt::object!(eager_compile = FlagScope::<bool>::construct(V8_FLAGS.p().wasm_lazy_compilation.p(), false));
    // We want to keep dynamic tiering enabled because that changes the code
    // Liftoff generates as well as optimizing compilers' behavior (especially
    // around inlining). We switch it to synchronous mode to avoid the
    // nondeterminism of background jobs finishing at random times.
    rt::object!(sync_tier_up = FlagScope::<bool>::construct(V8_FLAGS.p().wasm_sync_tier_up.p(), true));
    rt::scoped!(ErrorThrower, thrower = ErrorThrower::new(i_isolate, c"WasmFuzzerSyncCompile".p()));
    let compiled_module: MaybeDirectHandle<WasmModuleObject> = {
        rt::temp!(t, CompileTimeImports);
        rt::temp!(t_2, UniqueArray<u8>);
        rt::temp!(t_3, UniqueArray<u8>);
        get_wasm_engine().sync_compile(
            i_isolate,
            enabled_features,
            {
                compile_time_imports_for_fuzzing(t.p());
                t.live()
            },
            thrower.p(),
            {
                unique_copy_of(t_2.p(), wire_bytes);
                t_3.p().construct_2(t_2.live());
                t_3.live()
            },
            string_view::new(),
            MaybeDirectHandle::new(),
        )
    };
    check_eq!(valid, !compiled_module.is_null(), c"valid == !compiled_module.is_null()");
    check_eq!(!valid, thrower.error(), c"!valid == thrower.error()");
    if require_valid && !valid {
        fatal!(c"Generated module should validate, but got: %s".p(), thrower.error_msg());
    }
    thrower.reset();
    // Do not execute invalid modules, and return `-1` to avoid adding them to the
    // corpus. Even though invalid modules are also somewhat interesting to fuzz,
    // we will get them often enough via mutations, so we do not add them to the
    // corpus.
    if !valid {
        return -1;
    }
    execute_against_reference(i_isolate, compiled_module.to_handle_checked(), DEFAULT_MAX_FUZZER_EXECUTED_INSTRUCTIONS)
}
