// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/common/wasm/fuzzer-common.cc, test/common/wasm/fuzzer-common.h

use crate::experimental::fuzztests::modules_fuzztest::{Destroy, New};
use crate::imports::{__errno_location, mincore, strcmp, strerror};
use crate::include::{v8_isolate, v8_local_handle};
use crate::include::v8_context::ContextScope;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_internal::GB;
use crate::include::v8_isolate::{GarbageCollectionType, IsolateScope};
use crate::lib::iomanip;
use crate::lib::array::array;
use crate::lib::atomic::{AtomicBaseBool, MEMORY_ORDER_RELAXED, MEMORY_ORDER_SEQ_CST, atomic};
use crate::lib::initializer_list::{InitializerListWasmValue, initializer_list};
use crate::lib::iomanip::{print___iom_t6, setfill, setw};
use crate::lib::ios::{dec, hex};
use crate::lib::memory::{UniquePtrDebugSideTable, UniquePtrI8ArrayConst, allocator, eq_x, shared_ptr};
use crate::lib::optional::{OptionalMoveBaseExecutionResult, optional_2};
use crate::lib::ostream::{basic_ostream, print_i8, print_str, print_string, shl, shl_4};
use crate::lib::sstream::basic_ostringstream;
use crate::lib::string::{CharTraitsI8, basic_string, strstr_str};
use crate::lib::string_view::{basic_string_view, eq};
use crate::lib::unordered_map::UnorderedMapUsizeUsize;
use crate::lib::unordered_set::UnorderedSetUsize;
use crate::lib::utility::{PairUsizeHashValueTypeHashNodePtrHashIteratorHashMapIterator_6, pair};
use crate::lib::variant::{ImplWasmValuePrintSymbol, VariantPrintSymbol, get_2, get_if_3};
use crate::lib::vector::{
    VectorElementOfImplCorpusTypeAllocator, VectorGlobalTraceEntry, VectorMemoryTraceEntry, VectorU32Allocator,
    VectorWasmExport, VectorWasmFunction, VectorWasmGlobal, VectorWasmMemory, VectorWasmTable,
    VectorWasmValuePairAllocator, VectorWasmValueVariantAllocator, vector,
};
use crate::opaque::SharedFlagTag;
use crate::src::base::logging::{
    check, check_eq, check_eq_3, check_eq_4, check_gt_2, check_not_null, check_with_msg_2, cmp_eq_impl_ptr_7, fatal,
    v8_fatal,
};
use crate::src::base::platform::platform::OS;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::unique_array::{UniqueArray, unique_copy_of};
use crate::src::base::vector::{ConstVector, Vector, vector_of, vector_of_array_ref, vector_of_ref};
use crate::src::codegen::cpu_features::{CpuFeature, CpuFeatures};
use crate::src::common::globals::HeapObjectReferenceType;
use crate::src::copies::lib::ostream::endl;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::stack_guard::StackGuard;
use crate::src::flags::flags::{FlagList, FlagValue, V8_FLAGS};
use crate::src::handles::handles::{DirectHandle, DirectHandleVector, HandleScope};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::heap::{DisableConservativeStackScanningScopeForTesting, Heap};
use crate::src::objects::backing_store::BackingStore;
use crate::src::objects::casting::cast;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase};
use crate::src::objects::heap_object::{
    HeapObject, is_string, is_tuple2, is_wasm_array, is_wasm_custom_map, is_wasm_func_ref, is_wasm_struct,
};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::managed::CppGCManagedPtr;
use crate::src::objects::map::Map;
use crate::src::objects::object_predicates::is_smi_object;
use crate::src::objects::objects::{Brief, Object};
use crate::src::objects::oddball_predicates::{is_null_object, is_wasm_null};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::string::String;
use crate::src::objects::struct_::Tuple2;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject};
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::utils::allocation::commit_page_size;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::wasm::baseline::liftoff_compiler::{LiftoffOptions, LocationKindForDeopt, execute_liftoff_compilation};
use crate::src::wasm::canonical_types::{TypeCanonicalizer, get_type_canonicalizer};
use crate::src::wasm::compilation_environment::{CompilationEnv, CompilationState};
use crate::src::wasm::function_body_decoder::FunctionBody;
use crate::src::wasm::function_compiler::WasmCompilationResult;
use crate::src::wasm::module_compiler::{
    initialize_compilation_for_testing, tier_up_all_for_testing, validate_and_set_builtin_imports,
};
use crate::src::wasm::module_decoder::decode_wasm_module;
use crate::src::wasm::names_provider::NamesProvider;
use crate::src::wasm::string_builder_multiline::MultiLineStringBuilder;
use crate::src::wasm::struct_types::StructTypeBase;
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
    GetFieldValue, WasmArray, WasmCustomMap, WasmExportedFunction, WasmExportedFunctionData, WasmFuncRef,
    WasmInstanceObject, WasmInternalFunction, WasmMemoryObject, WasmModuleObject, WasmStruct, WasmTableObject,
    WasmTrustedInstanceData, WasmTypeInfo,
};
use crate::src::wasm::wasm_result::{ErrorThrower, Result, WasmError};
use crate::src::wasm::wasm_tier::ForDebugging;
use crate::src::wasm::wasm_tracing::{
    Eq, GlobalTraceEntry, MemoryTraceEntry, get_wasm_traces_for_testing, print_global_trace_string,
    print_memory_trace_string,
};
use crate::src::wasm::wasm_value::WasmValue;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::test_::common::copies::lib::memory::eq_i8;
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::common::wasm::wasm_module_runner::{
    call_wasm_function_for_testing, get_exported_function, make_default_arguments,
};
use crate::test_::fuzzer::fuzzer_support::FuzzerSupport;
use crate::tools::wasm::mjsunit_module_disassembler_impl::MjsunitModuleDis;

pub const DEFAULT_MAX_FUZZER_EXECUTED_INSTRUCTIONS: i32 = 1_000_000;

pub const MAX_FUZZER_INPUT_SIZE: i32 = 512;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmExecutionFuzzer {
    pub vptr: *const rt::Table,
}

impl WasmExecutionFuzzer {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const WASM_EXECUTION_FUZZER_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline]
    pub unsafe fn max_input_size(this: *const Self) -> usize { MAX_FUZZER_INPUT_SIZE as usize }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmExecutionFuzzerVtable {
    pub destroy: unsafe fn(*mut WasmExecutionFuzzer),
    pub delete: unsafe fn(*mut WasmExecutionFuzzer),
    pub max_input_size: unsafe fn(*const WasmExecutionFuzzer) -> usize,
    pub generate_module:
        unsafe fn(*mut WasmExecutionFuzzer, *mut Isolate, *mut Zone, ConstVector<u8>, *mut ZoneBuffer) -> bool,
}

pub static WASM_EXECUTION_FUZZER_VTABLE: rt::Const<(rt::VTable<WasmExecutionFuzzerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmExecutionFuzzerVtable {
            destroy: WasmExecutionFuzzer::destroy,
            delete: |p0| unsafe {
                WasmExecutionFuzzer::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            max_input_size: WasmExecutionFuzzer::max_input_size,
            generate_module: |p0, p1, p2, p3, p4| rt::pure_virtual(),
        },
    },));

/// This has to come after windows.h.
pub unsafe fn compile_all_functions_for_reference_execution(
    native_module: *mut NativeModule,
    max_steps: *mut i32,
) -> bool {
    let module = NativeModule::module(native_module);
    rt::object!(code_ref_scope = WasmCodeRefScope::construct());
    rt::scoped!(CompilationEnv, env = CompilationEnv::for_module(native_module));
    let wire_bytes_accessor = ModuleWireBytes::new(NativeModule::wire_bytes(native_module));
    let mut i = (*module).num_imported_functions as usize;
    while i < VectorWasmFunction::size(&raw const (*module).functions) {
        {
            let func = VectorWasmFunction::index_const(&raw const (*module).functions, i);
            let func_code = wire_bytes_accessor.get_function_bytes(func);
            let func_body = FunctionBody::new((*func).sig, (*func).code.offset(), func_code.begin(), func_code.end());
            rt::object!(
                WasmCompilationResult,
                result = execute_liftoff_compilation(
                    &raw mut env,
                    &raw const func_body,
                    &LiftoffOptions {
                        func_index: (*func).func_index as i32,
                        for_debugging: ForDebugging::ForDebugging,
                        counter_updates: NativeModule::counter_updates(native_module),
                        detected_features: std::ptr::null_mut::<WasmDetectedFeatures>(),
                        breakpoints: ConstVector::<i32>::new(),
                        dead_breakpoints: ConstVector::<i32>::new(),
                        debug_sidetable: std::ptr::null_mut::<UniquePtrDebugSideTable>(),
                        max_steps,
                        deopt_info_bytecode_offset: u32::MAX,
                        deopt_location_kind: LocationKindForDeopt::None
                    }
                )
            );
            if !WasmCompilationResult::succeeded(result) {
                // Liftoff compilation can bailout on x64 / ia32 if SSE4.1 is unavailable.
                if !CpuFeatures::is_supported(CpuFeature::SSE4_1) {
                    return false;
                }
                fatal!(c"Liftoff compilation failed on a valid module. Run with --trace-wasm-decoder (in a debug build) to see why.");
            }
            NativeModule::publish_code(native_module, NativeModule::add_compiled_code(native_module, result));
        }
        i += 1;
    }
    true
}

pub unsafe fn values_equivalent(init_lhs: *const WasmValue, init_rhs: *const WasmValue, isolate: *mut Isolate) -> bool {
    // Stack of elements to be checked.
    rt::object!(
        cmp = VectorWasmValuePairAllocator::construct_from_initializer_list_initializer_list_4(
            InitializerListWasmValue {
                __begin: &[pair::<WasmValue, WasmValue>::with_t1_wasm_value(init_lhs, init_rhs)]
                    as *const [pair<WasmValue, WasmValue>; 1]
                    as *const pair<WasmValue, WasmValue>,
                __size: 1
            }
        )
    );
    // Map of lhs objects we have already seen to their rhs object on the first
    // visit. This is needed to ensure a reasonable runtime for the check.
    // Example:
    //   (array.new $myArray 10 (array.new_default $myArray 10))
    // This creates a nested array where each outer array element is the same
    // inner array. Without memorizing the inner array, we'd end up performing
    // 100+ comparisons.
    rt::scoped!(UnorderedMapUsizeUsize, lhs_map = UnorderedMapUsizeUsize::new());
    let check_array = ValuesEquivalentClosure_2 { cmp, lhs_map: &raw mut lhs_map };
    let check_struct = ValuesEquivalentClosure { cmp, lhs_map: &raw mut lhs_map };
    while !VectorWasmValuePairAllocator::empty(cmp) {
        let pair { first: lhs, second: rhs } = *VectorWasmValuePairAllocator::back(cmp);
        VectorWasmValuePairAllocator::pop_back(cmp);
        if !WasmValue::type_(&raw const lhs).eq(WasmValue::type_(&raw const rhs)) {
            return false;
        }
        // top, bottom, void can't get here.
        rt::check!(!WasmValue::type_(&raw const lhs).base.is_sentinel(), v8_fatal, c"!lhs.type().is_sentinel()");
        if WasmValue::type_(&raw const lhs).base.is_numeric() {
            if !WasmValue::eq(&raw const lhs, &raw const rhs) {
                return false;
            }
            continue;
        }
        check!(WasmValue::type_(&raw const lhs).base.is_ref(), c"lhs.type().is_ref()");
        let lhs_ref = WasmValue::to_ref(&raw const lhs).deref_object();
        let rhs_ref = WasmValue::to_ref(&raw const rhs).deref_object();
        // Nulls and Smis can be compared by pointer equality.
        if is_null_object(lhs_ref) || is_wasm_null(lhs_ref) || is_smi_object(lhs_ref) {
            if rhs_ref.base.ne(lhs_ref.base) {
                return false;
            }
        } else if is_wasm_func_ref(lhs_ref) {
            if !is_wasm_func_ref(rhs_ref) {
                return false;
            }
            if WasmInternalFunction::function_index(
                WasmFuncRef::internal(
                    cast::<TaggedObject, Tagged<WasmFuncRef>, WasmFuncRef, Object>(lhs_ref).arrow(),
                    IsolateForSandbox::new::<Isolate>(isolate),
                )
                .arrow(),
            ) != WasmInternalFunction::function_index(
                WasmFuncRef::internal(
                    cast::<TaggedObject, Tagged<WasmFuncRef>, WasmFuncRef, Object>(rhs_ref).arrow(),
                    IsolateForSandbox::new::<Isolate>(isolate),
                )
                .arrow(),
            ) {
                return false;
            }
        } else if is_wasm_struct(lhs_ref) {
            if !is_wasm_struct(rhs_ref) {
                return false;
            }
            if !ValuesEquivalentClosure::call::<WasmStruct>(
                &raw const check_struct,
                cast::<TaggedObject, Tagged<WasmStruct>, WasmStruct, Object>(lhs_ref),
                cast::<TaggedObject, Tagged<WasmStruct>, WasmStruct, Object>(rhs_ref),
            ) {
                return false;
            }
        } else if is_wasm_custom_map(lhs_ref) {
            if !is_wasm_custom_map(rhs_ref) {
                return false;
            }
            if !ValuesEquivalentClosure::call::<WasmCustomMap>(
                &raw const check_struct,
                cast::<TaggedObject, Tagged<WasmCustomMap>, WasmCustomMap, Object>(lhs_ref),
                cast::<TaggedObject, Tagged<WasmCustomMap>, WasmCustomMap, Object>(rhs_ref),
            ) {
                return false;
            }
        } else if is_wasm_array(lhs_ref) {
            if !is_wasm_array(rhs_ref) {
                return false;
            }
            if !ValuesEquivalentClosure_2::call(
                &raw const check_array,
                cast::<TaggedObject, Tagged<WasmArray>, WasmArray, Object>(lhs_ref),
                cast::<TaggedObject, Tagged<WasmArray>, WasmArray, Object>(rhs_ref),
            ) {
                return false;
            }
        } else if is_string(lhs_ref) {
            if !is_string(rhs_ref) {
                return false;
            }
            if !String::equals(
                cast::<TaggedObject, Tagged<String>, String, Object>(lhs_ref).arrow(),
                cast::<TaggedObject, Tagged<String>, String, Object>(rhs_ref),
            ) {
                return false;
            }
        } else {
            {
                rt::temp!(t_2, StdoutStream);
                StdoutStream::construct(t_2.p());
                shl::<StdoutStream, 2>(
                    shl_4::<StdoutStream, *const Brief>(
                        shl::<StdoutStream, 43>(
                            t_2.live(),
                            rt::literal(b"Equivalence checking not implemented for: \0"),
                        ),
                        &Brief::new::<{ HeapObjectReferenceType::STRONG as i32 }>(lhs_ref.base),
                    ),
                    rt::literal(b"\n\0"),
                );
            }
            fatal!(
                c"Equivalence checking for instance type %d is not implemented (find printed object in output above)\n"
                    .as_ptr(),
                Map::instance_type(
                    HeapObject::map(cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(lhs_ref).arrow())
                        .arrow()
                ) as i32
            );
        }
    }
    true
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValuesEquivalentClosure_2 {
    pub cmp: *mut VectorWasmValuePairAllocator,
    pub lhs_map: *mut UnorderedMapUsizeUsize,
}

impl ValuesEquivalentClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, lhs: Tagged<WasmArray>, rhs: Tagged<WasmArray>) -> bool {
        let PairUsizeHashValueTypeHashNodePtrHashIteratorHashMapIterator_6 { first: iter, second: inserted } =
            UnorderedMapUsizeUsize::insert_move(
                (*this).lhs_map,
                &mut pair::<usize, usize>::with_u1(lhs.base.base.ptr(), rhs.base.base.ptr()),
            );
        if !inserted {
            return (*iter.arrow()).second == rhs.base.base.ptr();
        }
        if !WasmTypeInfo::type_(Map::wasm_type_info(HeapObject::map(lhs.arrow() as *const HeapObject).arrow()).arrow())
            .eq(WasmTypeInfo::type_(
                Map::wasm_type_info(HeapObject::map(rhs.arrow() as *const HeapObject).arrow()).arrow(),
            ))
        {
            return false;
        }
        if WasmArray::length(lhs.arrow()) != WasmArray::length(rhs.arrow()) {
            return false;
        }
        VectorWasmValuePairAllocator::reserve(
            (*this).cmp,
            VectorWasmValuePairAllocator::size((*this).cmp).wrapping_add(WasmArray::length(lhs.arrow()) as usize),
        );
        let mut i: u32 = 0;
        while i < WasmArray::length(lhs.arrow()) {
            VectorWasmValuePairAllocator::emplace_back::<*mut WasmValue, *mut WasmValue, WasmValue, WasmValue>(
                (*this).cmp,
                &mut WasmArray::get_element(lhs.arrow(), i),
                &mut WasmArray::get_element(rhs.arrow(), i),
            );
            i += 1;
        }
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValuesEquivalentClosure {
    pub cmp: *mut VectorWasmValuePairAllocator,
    pub lhs_map: *mut UnorderedMapUsizeUsize,
}

impl ValuesEquivalentClosure {
    #[inline]
    pub unsafe fn call<Struct: Copy>(this: *const Self, lhs: Tagged<Struct>, rhs: Tagged<Struct>) -> bool
    where
        Struct: GetFieldValue,
    {
        let PairUsizeHashValueTypeHashNodePtrHashIteratorHashMapIterator_6 { first: iter, second: inserted } =
            UnorderedMapUsizeUsize::insert_move(
                (*this).lhs_map,
                &mut pair::<usize, usize>::with_u1(lhs.base.base.ptr(), rhs.base.base.ptr()),
            );
        if !inserted {
            return (*iter.arrow()).second == rhs.base.base.ptr();
        }
        if !WasmTypeInfo::type_(Map::wasm_type_info(HeapObject::map(lhs.arrow() as *const HeapObject).arrow()).arrow())
            .eq(WasmTypeInfo::type_(
                Map::wasm_type_info(HeapObject::map(rhs.arrow() as *const HeapObject).arrow()).arrow(),
            ))
        {
            return false;
        }
        let type_ = TypeCanonicalizer::lookup_struct(
            get_type_canonicalizer(),
            WasmTypeInfo::type_index(
                Map::wasm_type_info(HeapObject::map(lhs.arrow() as *const HeapObject).arrow()).arrow(),
            ),
        );
        let field_count = StructTypeBase::field_count(type_ as *const StructTypeBase);
        for i in 0..field_count {
            VectorWasmValuePairAllocator::emplace_back::<*mut WasmValue, *mut WasmValue, WasmValue, WasmValue>(
                (*this).cmp,
                &mut <Struct as GetFieldValue>::get_field_value(lhs.arrow(), i),
                &mut <Struct as GetFieldValue>::get_field_value(rhs.arrow(), i),
            );
        }
        true
    }
}

pub unsafe fn print_value(os: *mut basic_ostream, value: *const WasmValue) {
    rt::object!(
        print_stack =
            VectorWasmValueVariantAllocator::construct_from_initializer_list(initializer_list::<VariantPrintSymbol> {
                __begin: &[VariantPrintSymbol::from_wasm_value(value)] as *const [VariantPrintSymbol; 1]
                    as *const VariantPrintSymbol,
                __size: 1
            })
    );
    rt::scoped!(UnorderedSetUsize, seen_objects = UnorderedSetUsize::new());
    while !VectorWasmValueVariantAllocator::empty(print_stack) {
        let mut task = *VectorWasmValueVariantAllocator::back(print_stack);
        VectorWasmValueVariantAllocator::pop_back(print_stack);
        let symbol = get_if_3::<VariantPrintSymbol, PrintSymbol, *mut ImplWasmValuePrintSymbol>(&raw mut task);
        if !symbol.is_null() {
            match *symbol {
                PrintSymbol::StructClose => {
                    print_str(os, c"}".as_ptr());
                }
                PrintSymbol::ArrayClose => {
                    print_str(os, c"]".as_ptr());
                }
                PrintSymbol::Comma => {
                    print_str(os, c", ".as_ptr());
                }
            }
        } else {
            let current_val = *get_2::<VariantPrintSymbol, WasmValue, 0, *mut ImplWasmValuePrintSymbol>(&raw mut task);
            if WasmValue::type_(&raw const current_val).base.is_numeric() {
                {
                    rt::temp!(t, basic_string<i8>);
                    WasmValue::to_string(t.p(), &raw const current_val);
                    print_string(os, t.live());
                }
            } else if WasmValue::type_(&raw const current_val).base.is_ref() {
                let ref_ = WasmValue::to_ref(&raw const current_val).deref_object();
                if is_null_object(ref_) || is_wasm_null(ref_) {
                    print_str(os, c"null".as_ptr());
                    continue;
                }
                if is_smi_object(ref_) || is_wasm_func_ref(ref_) {
                    {
                        rt::temp!(t, basic_string<i8>);
                        print_str(
                            print_string(print_str(os, c"<".as_ptr()), {
                                WasmValue::to_string(t.p(), &raw const current_val);
                                t.live()
                            }),
                            c">".as_ptr(),
                        );
                    }
                    continue;
                }
                if UnorderedSetUsize::count(&raw const seen_objects, &ref_.base.ptr()) != 0 {
                    print_str(os, c"<repeat>".as_ptr());
                    continue;
                }
                UnorderedSetUsize::insert(&raw mut seen_objects, &mut ref_.base.ptr());
                let print_struct = PrintValueClosure { print_stack, os };
                if is_wasm_struct(ref_) {
                    PrintValueClosure::call::<WasmStruct>(
                        &raw const print_struct,
                        cast::<TaggedObject, Tagged<WasmStruct>, WasmStruct, Object>(ref_),
                    );
                } else if is_wasm_custom_map(ref_) {
                    PrintValueClosure::call::<WasmCustomMap>(
                        &raw const print_struct,
                        cast::<TaggedObject, Tagged<WasmCustomMap>, WasmCustomMap, Object>(ref_),
                    );
                } else if is_wasm_array(ref_) {
                    let array_ref = cast::<TaggedObject, Tagged<WasmArray>, WasmArray, Object>(ref_);
                    let len = WasmArray::length(array_ref.arrow());
                    VectorWasmValueVariantAllocator::push_back_move_move_2(
                        print_stack,
                        &mut VariantPrintSymbol::new(PrintSymbol::ArrayClose),
                    );
                    let mut i = len;
                    while {
                        let v = i;
                        i = v.wrapping_sub(1);
                        v
                    } > 0
                    {
                        VectorWasmValueVariantAllocator::push_back_move_move_2(
                            print_stack,
                            &mut VariantPrintSymbol::from_wasm_value_move(&mut WasmArray::get_element(
                                array_ref.arrow(),
                                i,
                            )),
                        );
                        if i > 0 {
                            VectorWasmValueVariantAllocator::push_back_move_move_2(
                                print_stack,
                                &mut VariantPrintSymbol::new(PrintSymbol::Comma),
                            );
                        }
                    }
                    print_i8(os, b'[' as i8);
                } else {
                    {
                        rt::temp!(t, basic_string<i8>);
                        print_str(
                            print_string(print_str(os, c"<".as_ptr()), {
                                WasmValue::to_string(t.p(), &raw const current_val);
                                t.live()
                            }),
                            c">".as_ptr(),
                        );
                    }
                }
            } else {
                print_str(os, c"?".as_ptr());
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
    pub print_stack: *mut VectorWasmValueVariantAllocator,
    pub os: *mut basic_ostream,
}

impl PrintValueClosure {
    #[inline]
    pub unsafe fn call<Struct: Copy>(this: *const Self, ref_: Tagged<Struct>)
    where
        Struct: GetFieldValue,
    {
        let type_ = TypeCanonicalizer::lookup_struct(
            get_type_canonicalizer(),
            WasmTypeInfo::type_index(
                Map::wasm_type_info(HeapObject::map(ref_.arrow() as *const HeapObject).arrow()).arrow(),
            ),
        );
        let count = StructTypeBase::field_count(type_ as *const StructTypeBase);
        VectorWasmValueVariantAllocator::push_back_move_move_2(
            (*this).print_stack,
            &mut VariantPrintSymbol::new(PrintSymbol::StructClose),
        );
        let mut i = count;
        while {
            let v = i;
            i = v.wrapping_sub(1);
            v
        } > 0
        {
            VectorWasmValueVariantAllocator::push_back_move_move_2(
                (*this).print_stack,
                &mut VariantPrintSymbol::from_wasm_value_move(&mut <Struct as GetFieldValue>::get_field_value(
                    ref_.arrow(),
                    i,
                )),
            );
            if i > 0 {
                VectorWasmValueVariantAllocator::push_back_move_move_2(
                    (*this).print_stack,
                    &mut VariantPrintSymbol::new(PrintSymbol::Comma),
                );
            }
        }
        print_i8((*this).os, b'{' as i8);
    }
}

pub unsafe fn compare_and_print_traces<TraceEntry: Copy>(
    trace: *const vector<TraceEntry, allocator<TraceEntry>>,
    ref_trace: *const vector<TraceEntry, allocator<TraceEntry>>,
    native_module: *mut NativeModule,
    outs: *mut basic_ostream,
    print_entry: Option<unsafe fn(*const TraceEntry, *mut NativeModule, *mut basic_ostream)>,
) where
    TraceEntry: Eq,
{
    check_eq_3!(
        vector::<TraceEntry, allocator<TraceEntry>>::size(trace),
        vector::<TraceEntry, allocator<TraceEntry>>::size(ref_trace),
        c"trace.size() == ref_trace.size()"
    );
    // If the trace is small enough, just print everything.
    if vector::<TraceEntry, allocator<TraceEntry>>::size(trace) <= MAX_TRACES_TO_PRINT {
        let mut mismatches: u32 = 0;
        let mut i: usize = 0;
        while i < vector::<TraceEntry, allocator<TraceEntry>>::size(trace) {
            if !<TraceEntry as Eq>::eq(
                vector::<TraceEntry, allocator<TraceEntry>>::index_const(trace, i),
                vector::<TraceEntry, allocator<TraceEntry>>::index_const(ref_trace, i),
            ) {
                print_str(
                    basic_ostream::shl_usize(print_str(outs, c"Mismatch at line ".as_ptr()), i + 1),
                    c"\n".as_ptr(),
                );
                print_str(outs, c"  Reference: ".as_ptr());
                rt::known(print_entry)(
                    vector::<TraceEntry, allocator<TraceEntry>>::index_const(ref_trace, i),
                    native_module,
                    outs,
                );
                print_str(outs, c"\n  Actual:    ".as_ptr());
                rt::known(print_entry)(
                    vector::<TraceEntry, allocator<TraceEntry>>::index_const(trace, i),
                    native_module,
                    outs,
                );
                mismatches = mismatches.wrapping_add(1);
            } else {
                rt::known(print_entry)(
                    vector::<TraceEntry, allocator<TraceEntry>>::index_const(trace, i),
                    native_module,
                    outs,
                );
            }
            print_str(outs, c"\n".as_ptr());
            i += 1;
        }
        if mismatches == 0 {
            print_str(
                basic_ostream::shl_usize(
                    print_str(outs, c"Traces are identical (".as_ptr()),
                    vector::<TraceEntry, allocator<TraceEntry>>::size(trace),
                ),
                c" entries).\n".as_ptr(),
            );
        } else {
            print_str(
                basic_ostream::shl_usize(
                    print_str(
                        basic_ostream::shl_u32(print_str(outs, c"Found ".as_ptr()), mismatches),
                        c" mismatches in ".as_ptr(),
                    ),
                    vector::<TraceEntry, allocator<TraceEntry>>::size(trace),
                ),
                c" entries.\n".as_ptr(),
            );
        }
        return;
    }
    // Get the indices of each mismatch.
    rt::scoped!(
        VectorElementOfImplCorpusTypeAllocator,
        mismatch_indices = VectorElementOfImplCorpusTypeAllocator::new()
    );
    let mut i: usize = 0;
    while i < vector::<TraceEntry, allocator<TraceEntry>>::size(trace) {
        if !<TraceEntry as Eq>::eq(
            vector::<TraceEntry, allocator<TraceEntry>>::index_const(trace, i),
            vector::<TraceEntry, allocator<TraceEntry>>::index_const(ref_trace, i),
        ) {
            VectorElementOfImplCorpusTypeAllocator::push_back_usize_2(&raw mut mismatch_indices, i);
        }
        i = i.wrapping_add(1);
    }
    // If there are no mismatches, print the start and end of the trace.
    if VectorElementOfImplCorpusTypeAllocator::empty(&raw const mismatch_indices) {
        let half: usize = 50 / 2;
        for i in 0..half {
            rt::known(print_entry)(
                vector::<TraceEntry, allocator<TraceEntry>>::index_const(trace, i),
                native_module,
                outs,
            );
            print_str(outs, c"\n".as_ptr());
        }
        print_str(outs, c"[...]\n".as_ptr());
        let mut i = vector::<TraceEntry, allocator<TraceEntry>>::size(trace).wrapping_sub(half);
        while i < vector::<TraceEntry, allocator<TraceEntry>>::size(trace) {
            rt::known(print_entry)(
                vector::<TraceEntry, allocator<TraceEntry>>::index_const(trace, i),
                native_module,
                outs,
            );
            print_str(outs, c"\n".as_ptr());
            i += 1;
        }
        print_str(
            basic_ostream::shl_usize(
                print_str(outs, c"Traces are identical (".as_ptr()),
                vector::<TraceEntry, allocator<TraceEntry>>::size(trace),
            ),
            c" entries).\n".as_ptr(),
        );
        return;
    }
    // If there are mismatches, print the first mismatch with context and then the
    // rest of the mismatches.
    print_str(
        basic_ostream::shl_usize(
            print_str(
                basic_ostream::shl_usize(
                    print_str(outs, c"Found ".as_ptr()),
                    VectorElementOfImplCorpusTypeAllocator::size(&raw const mismatch_indices),
                ),
                c" mismatches in ".as_ptr(),
            ),
            vector::<TraceEntry, allocator<TraceEntry>>::size(trace),
        ),
        c" entries.\n".as_ptr(),
    );
    let first_mismatch_idx = *VectorElementOfImplCorpusTypeAllocator::index(&raw mut mismatch_indices, 0);
    print_str(
        basic_ostream::shl_usize(
            print_str(outs, c"\nContext around the first mismatch at line ".as_ptr()),
            first_mismatch_idx.wrapping_add(1),
        ),
        c":\n".as_ptr(),
    );
    let start_context: usize = if first_mismatch_idx > FIRST_MISMATCH_CONTEXT_SIZE {
        first_mismatch_idx - FIRST_MISMATCH_CONTEXT_SIZE
    } else {
        0
    };
    let end_context = vector::<TraceEntry, allocator<TraceEntry>>::size(trace)
        .min(first_mismatch_idx.wrapping_add(FIRST_MISMATCH_CONTEXT_SIZE).wrapping_add(1));
    for i in start_context..end_context {
        if !<TraceEntry as Eq>::eq(
            vector::<TraceEntry, allocator<TraceEntry>>::index_const(trace, i),
            vector::<TraceEntry, allocator<TraceEntry>>::index_const(ref_trace, i),
        ) {
            print_str(basic_ostream::shl_usize(print_str(outs, c"Mismatch at line ".as_ptr()), i + 1), c"\n".as_ptr());
            print_str(outs, c"  Reference: ".as_ptr());
            rt::known(print_entry)(
                vector::<TraceEntry, allocator<TraceEntry>>::index_const(ref_trace, i),
                native_module,
                outs,
            );
            print_str(outs, c"\n  Actual:    ".as_ptr());
            rt::known(print_entry)(
                vector::<TraceEntry, allocator<TraceEntry>>::index_const(trace, i),
                native_module,
                outs,
            );
            print_str(outs, c"\n".as_ptr());
        } else {
            print_str(basic_ostream::shl_usize(print_str(outs, c"Match    at line ".as_ptr()), i + 1), c": ".as_ptr());
            rt::known(print_entry)(
                vector::<TraceEntry, allocator<TraceEntry>>::index_const(trace, i),
                native_module,
                outs,
            );
            print_str(outs, c"\n".as_ptr());
        }
    }
    // Print the rest of mismatches.
    let last_printed_idx_in_context = end_context.wrapping_sub(1);
    let mismatches_to_print =
        VectorElementOfImplCorpusTypeAllocator::size(&raw const mismatch_indices).min(MAX_TRACES_TO_PRINT);
    for i in 1..mismatches_to_print {
        let current_mismatch_idx = *VectorElementOfImplCorpusTypeAllocator::index(&raw mut mismatch_indices, i);
        // Skip if this mismatch was already shown in the initial context.
        if current_mismatch_idx <= last_printed_idx_in_context {
            continue;
        }
        // If there's a gap between this mismatch and the previous one, print
        // "[...]".
        if current_mismatch_idx
            > (*VectorElementOfImplCorpusTypeAllocator::index(&raw mut mismatch_indices, i - 1)).wrapping_add(1)
        {
            print_str(outs, c"[...]\n".as_ptr());
        }
        print_str(
            basic_ostream::shl_usize(
                print_str(outs, c"Mismatch at line ".as_ptr()),
                current_mismatch_idx.wrapping_add(1),
            ),
            c"\n".as_ptr(),
        );
        print_str(outs, c"  Reference: ".as_ptr());
        rt::known(print_entry)(
            vector::<TraceEntry, allocator<TraceEntry>>::index_const(ref_trace, current_mismatch_idx),
            native_module,
            outs,
        );
        print_str(outs, c"\n  Actual:    ".as_ptr());
        rt::known(print_entry)(
            vector::<TraceEntry, allocator<TraceEntry>>::index_const(trace, current_mismatch_idx),
            native_module,
            outs,
        );
        print_str(outs, c"\n".as_ptr());
    }
    if VectorElementOfImplCorpusTypeAllocator::size(&raw const mismatch_indices) > MAX_TRACES_TO_PRINT {
        print_str(
            basic_ostream::shl_usize(
                print_str(outs, c"[... ".as_ptr()),
                VectorElementOfImplCorpusTypeAllocator::size(&raw const mismatch_indices)
                    .wrapping_sub(MAX_TRACES_TO_PRINT),
            ),
            c" more mismatches not shown]\n".as_ptr(),
        );
    }
}

pub const MAX_TRACES_TO_PRINT: usize = 50;

pub const FIRST_MISMATCH_CONTEXT_SIZE: usize = 10;

pub unsafe fn compare_and_print_memory_traces(
    memory_trace: *mut VectorMemoryTraceEntry,
    ref_memory_trace: *mut VectorMemoryTraceEntry,
    native_module: *mut NativeModule,
    outs: *mut basic_ostream,
) {
    compare_and_print_traces::<MemoryTraceEntry>(
        memory_trace,
        ref_memory_trace,
        native_module,
        outs,
        Some(print_memory_trace_string),
    );
}

pub unsafe fn compare_and_print_global_traces(
    global_trace: *mut VectorGlobalTraceEntry,
    ref_global_trace: *mut VectorGlobalTraceEntry,
    native_module: *mut NativeModule,
    outs: *mut basic_ostream,
) {
    compare_and_print_traces::<GlobalTraceEntry>(
        global_trace,
        ref_global_trace,
        native_module,
        outs,
        Some(print_global_trace_string),
    );
}

pub unsafe fn compile_time_imports_for_fuzzing(ret: *mut CompileTimeImports) {
    CompileTimeImports::construct(ret);
    let _result = rt::guard(ret);
    CompileTimeImports::add(ret, CompileTimeImport::JsString);
    CompileTimeImports::add(ret, CompileTimeImport::TextDecoder);
    CompileTimeImports::add(ret, CompileTimeImport::TextEncoder);
    core::mem::forget(_result);
}

/// Compile a baseline module. We pass a pointer to a max step counter and a
/// nondeterminsm flag that are updated during execution by Liftoff.
pub unsafe fn compile_reference_module(
    isolate: *mut Isolate,
    wire_bytes: ConstVector<u8>,
    max_steps: *mut i32,
) -> MaybeDirectHandle<WasmModuleObject> {
    // Create the native module.
    rt::scoped!(shared_ptr<NativeModule>, native_module = <shared_ptr<NativeModule>>::new());
    let no_verify_functions = false;
    let enabled_features = WasmEnabledFeatures::from_isolate(isolate);
    let mut detected_features = WasmDetectedFeatures::new();
    rt::object!(
        Result<shared_ptr<WasmModule>>,
        module_res = decode_wasm_module(enabled_features, wire_bytes, no_verify_functions, &raw mut detected_features)
    );
    check!(Result::<shared_ptr<WasmModule>>::ok(module_res), c"module_res.ok()");
    rt::scoped!(
        shared_ptr<WasmModule>,
        module = <shared_ptr<WasmModule>>::new_move(Result::<shared_ptr<WasmModule>>::value_mut(module_res))
    );
    rt::check!(!eq_x::<WasmModule>(module, std::ptr::null_mut::<rt::c_void>()), v8_fatal, c"(module) != nullptr");
    rt::object!(CompileTimeImports, compile_imports = compile_time_imports_for_fuzzing());
    rt::object!(
        WasmError,
        imports_error =
            validate_and_set_builtin_imports(module.get(), wire_bytes, compile_imports, &raw mut detected_features)
    );
    // The module was compiled before.
    rt::check!(!WasmError::has_error(imports_error), v8_fatal, c"!imports_error.has_error()");
    let code_size_estimate = WasmCodeManager::estimate_native_module_code_size(module.get());
    {
        rt::temp!(t, CompileTimeImports);
        rt::temp!(t_2, shared_ptr<NativeModule>);
        *t_2.p() = WasmEngine::new_native_module(
            get_wasm_engine(),
            isolate,
            enabled_features,
            detected_features,
            {
                compile_time_imports_for_fuzzing(t.p());
                t.live()
            },
            shared_ptr::<WasmModule, *const WasmModule>::from_shared_ptr_2(module),
            code_size_estimate,
        );
        <shared_ptr<NativeModule>>::assign_move(&raw mut native_module, t_2.live());
    }
    {
        rt::temp!(t, UniqueArray<u8>);
        rt::temp!(t_2, UniqueArray<u8, *const u8>);
        NativeModule::set_wire_bytes(native_module.arrow(), {
            UniqueArray::<u8, *const u8>::construct_2(t_2.p(), {
                unique_copy_of::<u8, ConstVector<u8>, ConstVector<u8>>(t.p(), wire_bytes);
                t.live()
            });
            t_2.live()
        });
    }
    // The value is -3 so that it is different than the compilation ID of actual
    // compilations, different than the sentinel value of the CompilationState
    // (-1) and the value used by native module deserialization (-2).
    let dummy_fuzzing_compilation_id: i32 = -3;
    CompilationState::set_compilation_id(
        NativeModule::compilation_state(native_module.arrow()),
        dummy_fuzzing_compilation_id,
    );
    initialize_compilation_for_testing(native_module.get());
    // Compile all functions with Liftoff.
    // This can fail on missing CPU features.
    if !compile_all_functions_for_reference_execution(native_module.get(), max_steps) {
        return MaybeDirectHandle::new();
    }
    // Create the module object.
    let script =
        WasmEngine::get_or_create_script(get_wasm_engine(), isolate, &raw const native_module, *NO_SOURCE_URL.p());
    TypeCanonicalizer::prepare_for_canonical_type_id(
        isolate,
        WasmModule::max_canonical_type_index(module.arrow()),
        StrongAlias::<SharedFlagTag, bool>::new((*module.arrow()).has_shared_part),
    );
    MaybeDirectHandle::from_direct_handle(WasmModuleObject::make(isolate, script, MaybeDirectHandle::<Map>::new()))
}

/// Create the module object.
pub static NO_SOURCE_URL: rt::Const<basic_string_view<i8, CharTraitsI8>> = rt::Const::new(rt::zeroed());

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExecutionResult {
    pub instance: DirectHandle<WasmInstanceObject>,
    pub exception: UniquePtrI8ArrayConst,
    pub result: i32,
    pub should_execute_non_reference: bool,
}

impl ExecutionResult {
    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        Self {
            instance: (*p1).instance,
            exception: UniquePtrI8ArrayConst::new_move(&raw mut (*p1).exception),
            result: (*p1).result,
            should_execute_non_reference: (*p1).should_execute_non_reference,
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UniquePtrI8ArrayConst::destroy(&raw mut (*this).exception); }
}

impl New<*mut ExecutionResult, false, (), (), (), false> for ExecutionResult {
    #[inline(always)]
    unsafe fn new(p1: *mut Self) -> Self { ExecutionResult::new_move(p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for ExecutionResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { ExecutionResult::destroy(this) }
}

impl rt::Destroy for ExecutionResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExecutionResult) { ExecutionResult::destroy(this) }
}

pub unsafe fn execute_reference_run(
    isolate: *mut Isolate,
    wire_bytes: ConstVector<u8>,
    exported_main_function_index: i32,
    max_executed_instructions: i32,
) -> ExecutionResult {
    // The reference module uses a special compilation mode of Liftoff for
    // termination detection, and that would be undone by flushing that code.
    rt::object!(
        no_liftoff_code_flushing = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).flush_liftoff_code, false)
    );
    let mut max_steps = max_executed_instructions;
    rt::object!(
        reference_module_zone = Zone::construct(Isolate::allocator(isolate), c"wasm reference module".as_ptr())
    );
    let mut module_ref = DirectHandle::<WasmModuleObject>::new();
    if !compile_reference_module(isolate, wire_bytes, &raw mut max_steps).to_handle(&raw mut module_ref) {
        return ExecutionResult {
            instance: DirectHandle::<WasmInstanceObject>::new(),
            exception: UniquePtrI8ArrayConst::new_2(),
            result: -1,
            should_execute_non_reference: false,
        };
    }
    let mut instance_ref = DirectHandle::<WasmInstanceObject>::new();
    // Before execution, there should be no dangling nondeterminism registered on
    // the engine, no pending exception, and no termination request.
    // Try to instantiate the reference instance, return if it fails.
    {
        rt::object!(thrower = ErrorThrower::construct(isolate, c"ExecuteAgainstReference".as_ptr()));
        if !WasmEngine::sync_instantiate(
            get_wasm_engine(),
            isolate,
            thrower,
            module_ref,
            /* no imports */ MaybeDirectHandle::<JSReceiver>::new(),
            MaybeDirectHandle::<Map>::new(),
        )
        .to_handle(&raw mut instance_ref)
        {
            Isolate::clear_exception(isolate);
            ErrorThrower::reset(thrower); // Ignore errors.
            return ExecutionResult {
                instance: DirectHandle::<WasmInstanceObject>::new(),
                exception: UniquePtrI8ArrayConst::new_2(),
                result: -1,
                should_execute_non_reference: false,
            };
        }
    }
    // Get the "main" exported function. We checked before that this exists.
    let mut main_function = DirectHandle::<WasmExportedFunction>::new();
    check!(
        get_exported_function(isolate, instance_ref, c"main".as_ptr()).to_handle(&raw mut main_function),
        c"testing::GetExportedFunction(isolate, instance_ref, \"main\") .ToHandle(&main_function)"
    );
    let mut oom_callback_data =
        OomCallbackData { isolate, max_steps: &raw mut max_steps, heap_limit_reached: false, initial_limit: 0 };
    let heap_limit_callback = ExecuteReferenceRunClosure { _empty: 0 };
    Heap::add_near_heap_limit_callback(
        Isolate::heap(isolate),
        ExecuteReferenceRunClosure::to_fn(&raw const heap_limit_callback),
        &raw mut oom_callback_data as *mut rt::c_void,
    );
    let func_data = SharedFunctionInfo::wasm_exported_function_data(
        JSFunction::shared(main_function.arrow().arrow().arrow() as *const JSFunction).arrow(),
    );
    let sig = (*VectorWasmFunction::index_const(
        &raw const (*WasmTrustedInstanceData::module(
            WasmExportedFunctionData::instance_data(func_data.arrow()).arrow(),
        ))
        .functions,
        WasmExportedFunctionData::function_index(func_data.arrow()) as usize,
    ))
    .sig;
    rt::object!(DirectHandleVector<Object>, compiled_args = make_default_arguments(isolate, sig));
    rt::scoped!(UniquePtrI8ArrayConst, exception = UniquePtrI8ArrayConst::new_2());
    let result_ref = call_wasm_function_for_testing(
        isolate,
        instance_ref,
        c"main".as_ptr(),
        vector_of::<DirectHandleVector<Object>, DirectHandle<Object>>(compiled_args).to_object_direct_handle_vector(),
        &raw mut exception,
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
    Heap::remove_near_heap_limit_callback(
        Isolate::heap(isolate),
        ExecuteReferenceRunClosure::to_fn(&raw const heap_limit_callback),
        oom_callback_data.initial_limit,
    );
    if oom_callback_data.heap_limit_reached {
        execute = false;
        StackGuard::clear_terminate_execution(Isolate::stack_guard(isolate));
    }
    if exception.to_bool_i8() {
        if strcmp(exception.get(), c"RangeError: Maximum call stack size exceeded".as_ptr()) == 0 {
            // There was a stack overflow, which may happen nondeterministically. We
            // cannot guarantee the behavior of the test module, and in particular it
            // may not terminate.
            execute = false;
        }
    }
    if !execute {
        // Before discarding the module, see if Turbofan runs into any DCHECKs.
        tier_up_all_for_testing(
            isolate,
            WasmInstanceObject::trusted_data(
                instance_ref.arrow().arrow().arrow(),
                IsolateForSandbox::new::<Isolate>(isolate),
            ),
        );
        return ExecutionResult {
            instance: DirectHandle::<WasmInstanceObject>::new(),
            exception: UniquePtrI8ArrayConst::new_2(),
            result: -1,
            should_execute_non_reference: false,
        };
    }
    ExecutionResult {
        instance: instance_ref,
        exception: UniquePtrI8ArrayConst::new_move(&raw mut exception),
        result: result_ref,
        should_execute_non_reference: true,
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OomCallbackData {
    pub isolate: *mut Isolate,
    pub max_steps: *mut i32,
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
    pub unsafe fn __invoke(raw_data: *mut rt::c_void, current_limit: usize, initial_limit: usize) -> usize {
        Self::call(std::ptr::null::<Self>(), raw_data, current_limit, initial_limit)
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void, usize, usize) -> usize> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(
        this: *const Self,
        raw_data: *mut rt::c_void,
        current_limit: usize,
        initial_limit: usize,
    ) -> usize {
        let data = raw_data as *mut OomCallbackData;
        if (*data).heap_limit_reached {
            return initial_limit;
        }
        (*data).heap_limit_reached = true;
        (*data).initial_limit = initial_limit;
        // We can not throw an exception directly at this point, so we try to stop
        // execution as soon as possible by
        // 1) requesting termination (on the next stack check, or checked in runtime
        //    functions), and
        // 2) resetting max_steps to 0, which will make the reference run stop on
        //    the next instruction.
        StackGuard::request_terminate_execution(Isolate::stack_guard((*data).isolate));
        *(*data).max_steps = 0;
        // Return a generously raised limit to maximize the chance to finish
        // executing until one of the two conditions created above is detected.
        initial_limit.wrapping_mul(4)
    }
}

/// This function instantiates and runs the module for the actual, non-reference
/// run.
pub unsafe fn execute_non_reference_run(
    ret: *mut optional_2<ExecutionResult, OptionalMoveBaseExecutionResult>,
    isolate: *mut Isolate,
    module: *const WasmModule,
    module_object: DirectHandle<WasmModuleObject>,
    exported_main: i32,
) {
    let mut instance = DirectHandle::<WasmInstanceObject>::new();
    {
        rt::object!(thrower = ErrorThrower::construct(isolate, c"ExecuteNonReferenceRun".as_ptr()));
        if !WasmEngine::sync_instantiate(
            get_wasm_engine(),
            isolate,
            thrower,
            module_object,
            /* no imports */ MaybeDirectHandle::<JSReceiver>::new(),
            MaybeDirectHandle::<Map>::new(),
        )
        .to_handle(&raw mut instance)
        {
            check!(ErrorThrower::error(thrower), c"thrower.error()");
            // The only reason to fail this instantiation should be OOM, because
            // there is a previous instantiation in the reference run.
            if !strstr_str(ErrorThrower::error_msg(thrower), c"Out of memory".as_ptr()).is_null() {
                // The initial memory size might be too large for instantiation
                // (especially on 32 bit systems), therefore do not treat it as a fuzzer
                // failure.
                *ret = optional_2::<ExecutionResult, OptionalMoveBaseExecutionResult>::new();
                return;
            }
            fatal!(c"Instantiation failed unexpectedly: %s".as_ptr(), ErrorThrower::error_msg(thrower));
        }
        check!(!ErrorThrower::error(thrower), c"!thrower.error()");
    }
    rt::scoped!(UniquePtrI8ArrayConst, exception = UniquePtrI8ArrayConst::new_2());
    let sig = (*VectorWasmFunction::index_const(&raw const (*module).functions, exported_main as usize)).sig;
    rt::object!(DirectHandleVector<Object>, compiled_args = make_default_arguments(isolate, sig));
    let result = call_wasm_function_for_testing(
        isolate,
        instance,
        c"main".as_ptr(),
        vector_of::<DirectHandleVector<Object>, DirectHandle<Object>>(compiled_args).to_object_direct_handle_vector(),
        &raw mut exception,
    );
    if exception.to_bool_i8() {
        if strcmp(exception.get(), c"RangeError: Maximum call stack size exceeded".as_ptr()) == 0 {
            // There was a stack overflow. The reference run didn't have one,
            // otherwise we wouldn't have gotten here; but we have seen cases where
            // TF stack frames are slightly larger and optimized code hence
            // runs into a stack overflow where unoptimized code didn't.
            // Just ignore this, it's not a bug.
            *ret = optional_2::<ExecutionResult, OptionalMoveBaseExecutionResult>::new();
            return;
        }
    }
    *ret = {
        optional_2::<ExecutionResult, OptionalMoveBaseExecutionResult>::from_v(
            &mut rt::scoped(ExecutionResult {
                instance,
                exception: UniquePtrI8ArrayConst::new_move(&raw mut exception),
                result,
                should_execute_non_reference: false,
            })
            .0,
        )
    };
}

pub unsafe fn find_exported_main_function(module: *const WasmModule, wire_bytes: ConstVector<u8>) -> i32 {
    for exp in rt::each(
        VectorWasmExport::begin_const(&raw const (*module).export_table).__i,
        VectorWasmExport::end_const(&raw const (*module).export_table).__i,
    ) {
        if (*exp).kind != EXTERNAL_FUNCTION {
            continue;
        }
        let name = basic_string_view::<i8, CharTraitsI8>::with_s(
            wire_bytes.begin().offset((*exp).name.offset() as isize) as *const i8,
            (*exp).name.length() as usize,
        );
        if !eq(
            name,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"main".as_ptr(),
                __size: 4,
                _of: std::marker::PhantomData,
            },
        ) {
            continue;
        }
        return (*exp).index as i32;
    }
    -1
}

pub unsafe fn globals_match(
    isolate: *mut Isolate,
    module: *const WasmModule,
    instance_data: Tagged<WasmTrustedInstanceData>,
    ref_instance_data: Tagged<WasmTrustedInstanceData>,
    print_difference: bool,
) -> bool {
    let globals_count = VectorWasmGlobal::size(&raw const (*module).globals);
    let mut global_mismatches: i32 = 0;
    for i in 0..globals_count {
        let global = VectorWasmGlobal::index_const(&raw const (*module).globals, i);
        let value = WasmTrustedInstanceData::get_global_value(instance_data.arrow(), isolate, global);
        let ref_value = WasmTrustedInstanceData::get_global_value(ref_instance_data.arrow(), isolate, global);
        if !values_equivalent(&raw const value, &raw const ref_value, isolate) {
            if print_difference {
                rt::object!(ss = basic_ostringstream::construct());
                print_str(
                    basic_ostream::shl_usize(
                        print_str(ss as *mut basic_ostream, c"Error: Global variables at index ".as_ptr()),
                        i,
                    ),
                    c" have different values!\n".as_ptr(),
                );
                print_str(ss as *mut basic_ostream, c"  - Reference: ".as_ptr());
                print_value(ss as *mut basic_ostream, &raw const ref_value);
                print_str(ss as *mut basic_ostream, c"\n  - Actual:    ".as_ptr());
                print_value(ss as *mut basic_ostream, &raw const value);
                {
                    rt::temp!(t, basic_string<i8>);
                    OS::print_error(
                        c"%s\n".as_ptr(),
                        rt::va!(<basic_string<i8>>::c_str({
                            basic_ostringstream::str(t.p(), ss);
                            t.live()
                        })),
                    );
                }
            }
            global_mismatches = global_mismatches.wrapping_add(1);
        }
    }
    global_mismatches == 0
}

/// Compares two memory regions efficiently by skipping non-resident pages.
/// Processes memory in batches to minimize metadata overhead.
pub unsafe fn sparse_memory_equal(addr1: *mut u8, addr2: *mut u8, total_length: usize) -> bool {
    if total_length == 0 {
        return true;
    }
    let page_size = commit_page_size();
    const { assert!(MAX_MEMORY64_SIZE <= 16 * GB as usize) };
    let total_pages: usize = rt::div(total_length, page_size);
    // Process in fixed-size stack-allocated batches (32 KB on Windows, 2 KB on
    // POSIX) to avoid large heap allocations when near the OS commit limit.
    let batch_pages: usize = 1024;
    rt::local!(storage, array<u8, 2048>);
    let mut page_offset: usize = 0;
    while page_offset < total_pages {
        let batch_pages_2 = batch_pages.min(total_pages.wrapping_sub(page_offset));
        let batch_addr1 = addr1.add(page_offset.wrapping_mul(page_size));
        let batch_addr2 = addr2.add(page_offset.wrapping_mul(page_size));
        let vec1 = array::<u8, 2048>::data(storage);
        let vec2 = array::<u8, 2048>::data(storage).add(batch_pages_2);
        let batch_byte_length = batch_pages_2.wrapping_mul(page_size);
        if mincore(batch_addr1 as *mut rt::c_void, batch_byte_length, vec1) != 0
            || mincore(batch_addr2 as *mut rt::c_void, batch_byte_length, vec2) != 0
        {
            fatal!(c"mincore failed: %s".as_ptr(), strerror(*__errno_location()));
        }
        let is_resident = SparseMemoryEqualClosure { _empty: 0 };
        for i in 0..batch_pages_2 {
            let p1_res = SparseMemoryEqualClosure::call(&raw const is_resident, *vec1.add(i));
            let p2_res = SparseMemoryEqualClosure::call(&raw const is_resident, *vec2.add(i));
            // Compare pages if at least one is resident.
            if !p1_res && !p2_res {
                continue;
            }
            if rt::memcmp(
                batch_addr1.add(i.wrapping_mul(page_size)) as *const rt::c_void,
                batch_addr2.add(i.wrapping_mul(page_size)) as *const rt::c_void,
                page_size,
            ) != 0
            {
                return false;
            }
        }
        page_offset = page_offset.wrapping_add(batch_pages);
    }
    true
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SparseMemoryEqualClosure {
    pub _empty: u8,
}

impl SparseMemoryEqualClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, val: u8) -> bool { (val & 1) != 0 }
}

pub unsafe fn memories_match(
    isolate: *mut Isolate,
    module: *const WasmModule,
    instance_data: Tagged<WasmTrustedInstanceData>,
    ref_instance_data: Tagged<WasmTrustedInstanceData>,
    print_difference: bool,
) -> bool {
    let mut memory_mismatches: i32 = 0;
    let memories_count = VectorWasmMemory::size(&raw const (*module).memories);
    for i in 0..memories_count {
        let memory_index = (*VectorWasmMemory::index_const(&raw const (*module).memories, i)).index as i32;
        let memory = WasmTrustedInstanceData::memory_object(instance_data.arrow(), memory_index);
        let ref_memory = WasmTrustedInstanceData::memory_object(ref_instance_data.arrow(), memory_index);
        rt::scoped!(CppGCManagedPtr<BackingStore>, store = WasmMemoryObject::backing_store(memory.arrow()));
        rt::scoped!(CppGCManagedPtr<BackingStore>, ref_store = WasmMemoryObject::backing_store(ref_memory.arrow()));
        let memory_size =
            BackingStore::byte_length(CppGCManagedPtr::<BackingStore>::arrow(&raw mut store), MEMORY_ORDER_RELAXED);
        let ref_memory_size =
            BackingStore::byte_length(CppGCManagedPtr::<BackingStore>::arrow(&raw mut ref_store), MEMORY_ORDER_RELAXED);
        if ref_memory_size != memory_size {
            memory_mismatches = memory_mismatches.wrapping_add(1);
            if print_difference {
                rt::object!(ss = basic_ostringstream::construct());
                print_str(
                    basic_ostream::shl_usize(
                        print_str(ss as *mut basic_ostream, c"Error: Memories at index ".as_ptr()),
                        i,
                    ),
                    c" have different sizes!\n".as_ptr(),
                );
                print_str(
                    basic_ostream::shl_usize(
                        print_str(ss as *mut basic_ostream, c"  - Reference: ".as_ptr()),
                        ref_memory_size,
                    ),
                    c" bytes\n;".as_ptr(),
                );
                basic_ostream::shl(
                    print_str(
                        basic_ostream::shl_usize(
                            print_str(ss as *mut basic_ostream, c"  - Actual:    ".as_ptr()),
                            memory_size,
                        ),
                        c" bytes".as_ptr(),
                    ),
                    Some(endl),
                );
                {
                    rt::temp!(t, basic_string<i8>);
                    OS::print_error(
                        c"%s".as_ptr(),
                        rt::va!(<basic_string<i8>>::c_str({
                            basic_ostringstream::str(t.p(), ss);
                            t.live()
                        })),
                    );
                }
            }
            continue;
        }
        let data = BackingStore::buffer_start(CppGCManagedPtr::<BackingStore>::arrow(&raw mut store)) as *mut u8;
        let ref_data =
            BackingStore::buffer_start(CppGCManagedPtr::<BackingStore>::arrow(&raw mut ref_store)) as *mut u8;
        let memory_equal = sparse_memory_equal(ref_data, data, memory_size);
        if memory_equal {
            continue;
        }
        memory_mismatches = memory_mismatches.wrapping_add(1);
        if !print_difference {
            continue;
        }
        let block_size: i32 = 16;
        let print_mem_block = MemoriesMatchClosure { _empty: 0 };
        if memory_size != 0 {
            check_not_null!(data, c"(data) != nullptr");
            check_not_null!(ref_data, c"(ref_data) != nullptr");
            let mut j: usize = 0;
            while j < memory_size {
                if rt::memcmp(
                    ref_data.add(j) as *const rt::c_void,
                    data.add(j) as *const rt::c_void,
                    block_size as usize,
                ) != 0
                {
                    rt::object!(ss = basic_ostringstream::construct());
                    basic_ostream::shl_2(
                        print_str(
                            basic_ostream::shl_usize(
                                print_str(
                                    basic_ostream::shl_usize(
                                        basic_ostream::shl_2(
                                            print_str(
                                                basic_ostream::shl_usize(
                                                    print_str(
                                                        basic_ostream::shl_usize(
                                                            basic_ostream::shl_2(
                                                                print_str(
                                                                    ss as *mut basic_ostream,
                                                                    c"Error: Memory difference found in range 0x"
                                                                        .as_ptr(),
                                                                ),
                                                                Some(hex),
                                                            ),
                                                            j,
                                                        ),
                                                        c"-0x".as_ptr(),
                                                    ),
                                                    j.wrapping_add(block_size as usize),
                                                ),
                                                c" (".as_ptr(),
                                            ),
                                            Some(dec),
                                        ),
                                        j,
                                    ),
                                    c"-".as_ptr(),
                                ),
                                j.wrapping_add(block_size as usize),
                            ),
                            c")!\n".as_ptr(),
                        ),
                        Some(hex),
                    );
                    print_str(ss as *mut basic_ostream, c"  - Reference: ".as_ptr());
                    MemoriesMatchClosure::call(&raw const print_mem_block, ss as *mut basic_ostream, ref_data.add(j));
                    print_str(ss as *mut basic_ostream, c"\n  - Actual:    ".as_ptr());
                    MemoriesMatchClosure::call(&raw const print_mem_block, ss as *mut basic_ostream, data.add(j));
                    basic_ostream::shl_2(ss as *mut basic_ostream, Some(dec));
                    print_str(ss as *mut basic_ostream, c"\n               ".as_ptr());
                    for k in 0..block_size as usize {
                        if *ref_data.add(j.wrapping_add(k)) != *data.add(j.wrapping_add(k)) {
                            print_str(ss as *mut basic_ostream, c"^^ ".as_ptr());
                        } else {
                            print_str(ss as *mut basic_ostream, c"   ".as_ptr());
                        }
                        if (k + 1) % 4 == 0 {
                            print_str(ss as *mut basic_ostream, c" ".as_ptr());
                        }
                    }
                    {
                        rt::temp!(t, basic_string<i8>);
                        OS::print_error(
                            c"%s\n".as_ptr(),
                            rt::va!(<basic_string<i8>>::c_str({
                                basic_ostringstream::str(t.p(), ss);
                                t.live()
                            })),
                        );
                    }
                }
                j = j.wrapping_add(block_size as usize);
            }
        }
    }
    memory_mismatches == 0
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoriesMatchClosure {
    pub _empty: u8,
}

impl MemoriesMatchClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, os: *mut basic_ostream, buffer: *const u8) {
        for k in 0..16usize {
            print_str(
                basic_ostream::shl_u32(
                    iomanip::print_i8(print___iom_t6(os, setw(2)), setfill(b'0' as i8)),
                    *buffer.add(k) as u32,
                ),
                c" ".as_ptr(),
            );
            if (k + 1) % 4 == 0 {
                print_str(os, c" ".as_ptr());
            }
        }
    }
}

pub unsafe fn tables_match(
    isolate: *mut Isolate,
    module: *const WasmModule,
    instance_data: Tagged<WasmTrustedInstanceData>,
    ref_instance_data: Tagged<WasmTrustedInstanceData>,
    print_difference: bool,
) -> bool {
    let tables_count = VectorWasmTable::size(&raw const (*module).tables);
    let tables = WasmTrustedInstanceData::tables(instance_data.arrow());
    let ref_tables = WasmTrustedInstanceData::tables(ref_instance_data.arrow());
    let mut table_mismatches: i32 = 0;
    for i in 0..tables_count {
        let table_index = i as i32;
        let table = cast::<TaggedObject, Tagged<WasmTableObject>, WasmTableObject, Object>(<TaggedArrayBase<
            FixedArray,
            Object,
        >>::get(
            tables.arrow() as *const TaggedArrayBase<FixedArray, Object>,
            table_index as u32,
        ));
        let ref_table = cast::<TaggedObject, Tagged<WasmTableObject>, WasmTableObject, Object>(<TaggedArrayBase<
            FixedArray,
            Object,
        >>::get(
            ref_tables.arrow() as *const TaggedArrayBase<FixedArray, Object>,
            table_index as u32,
        ));
        let length = WasmTableObject::current_length(table.arrow());
        let ref_length = WasmTableObject::current_length(ref_table.arrow());
        if ref_length != length {
            table_mismatches = table_mismatches.wrapping_add(1);
            if print_difference {
                rt::object!(ss = basic_ostringstream::construct());
                print_str(
                    basic_ostream::shl_usize(
                        print_str(ss as *mut basic_ostream, c"Error: Tables at index ".as_ptr()),
                        i,
                    ),
                    c" have different lengths!\n".as_ptr(),
                );
                print_str(
                    basic_ostream::shl_i32(
                        print_str(ss as *mut basic_ostream, c"  - Reference: ".as_ptr()),
                        ref_length,
                    ),
                    c"\n".as_ptr(),
                );
                basic_ostream::shl(
                    basic_ostream::shl_i32(print_str(ss as *mut basic_ostream, c"  - Actual:    ".as_ptr()), length),
                    Some(endl),
                );
                {
                    rt::temp!(t, basic_string<i8>);
                    OS::print_error(
                        c"%s".as_ptr(),
                        rt::va!(<basic_string<i8>>::c_str({
                            basic_ostringstream::str(t.p(), ss);
                            t.live()
                        })),
                    );
                }
            }
            continue;
        }
        let table_entries = WasmTableObject::entries(table.arrow());
        let ref_table_entries = WasmTableObject::entries(ref_table.arrow());
        for j in 0..length {
            // TODO(clemensb): Avoid handle allocation.
            let entry = DirectHandle::<Object>::with_object_object(
                <TaggedArrayBase<FixedArray, Object>>::get(
                    table_entries.arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    j as u32,
                ),
                isolate,
            );
            let ref_entry = DirectHandle::<Object>::with_object_object(
                <TaggedArrayBase<FixedArray, Object>>::get(
                    ref_table_entries.arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    j as u32,
                ),
                isolate,
            );
            // TODO(clemensb): Avoid putting Tuple2 in WasmValue.
            rt::local!(
                value = WasmValue::construct_with_ref(entry, WasmTableObject::canonical_type(table.arrow(), module))
            );
            rt::local!(
                ref_value = WasmValue::construct_with_ref(
                    ref_entry,
                    WasmTableObject::canonical_type(ref_table.arrow(), module)
                )
            );
            // Tuple2 is used as placeholder in tables (see
            // `WasmTableObject::set_function_table_placeholder`). They reference the
            // instance and the function index; just check the stored function index.
            if !is_wasm_null(entry.deref_object()) && is_tuple2(entry.deref_object()) {
                if !is_wasm_null(ref_entry.deref_object())
                    && is_tuple2(ref_entry.deref_object())
                    && Tuple2::value2(
                        cast::<TaggedObject, Tagged<Tuple2>, Tuple2, Object>(entry.deref_object()).arrow(),
                    )
                    .base
                    .eq(Tuple2::value2(
                        cast::<TaggedObject, Tagged<Tuple2>, Tuple2, Object>(ref_entry.deref_object()).arrow(),
                    )
                    .base)
                {
                    continue;
                }
            } else if values_equivalent(value, ref_value, isolate) {
                continue;
            }
            table_mismatches = table_mismatches.wrapping_add(1);
            if print_difference {
                rt::object!(ss = basic_ostringstream::construct());
                print_str(
                    basic_ostream::shl_usize(
                        print_str(
                            basic_ostream::shl_i32(
                                print_str(ss as *mut basic_ostream, c"Error: Table entries at index ".as_ptr()),
                                j,
                            ),
                            c" of table ".as_ptr(),
                        ),
                        i,
                    ),
                    c" have different values!\n".as_ptr(),
                );
                print_str(ss as *mut basic_ostream, c"  - Reference: ".as_ptr());
                print_value(ss as *mut basic_ostream, ref_value);
                print_str(ss as *mut basic_ostream, c"\n  - Actual:    ".as_ptr());
                print_value(ss as *mut basic_ostream, value);
                {
                    rt::temp!(t, basic_string<i8>);
                    OS::print_error(
                        c"%s\n".as_ptr(),
                        rt::va!(<basic_string<i8>>::c_str({
                            basic_ostringstream::str(t.p(), ss);
                            t.live()
                        })),
                    );
                }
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
    isolate: *mut Isolate,
    module_object: DirectHandle<WasmModuleObject>,
    max_executed_instructions: i32,
) -> i32 {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    rt::scoped!(
        CppGCManagedPtr<NativeModule>,
        native_module = WasmModuleObject::native_module(module_object.arrow().arrow().arrow())
    );
    let module = NativeModule::module(CppGCManagedPtr::<NativeModule>::arrow(&raw mut native_module));
    let wire_bytes = NativeModule::wire_bytes(CppGCManagedPtr::<NativeModule>::arrow(&raw mut native_module));
    let exported_main = find_exported_main_function(module, wire_bytes);
    if exported_main < 0 {
        return -1;
    }
    // We do not instantiate the module if there is a start function, because a
    // start function can contain an infinite loop which we cannot handle.
    if (*module).start_function_index >= 0 {
        return -1;
    }
    rt::scoped!(
        ExecutionResult,
        ref_result = execute_reference_run(isolate, wire_bytes, exported_main, max_executed_instructions)
    );
    if !ref_result.should_execute_non_reference {
        return -1;
    }
    rt::object!(optional_2<ExecutionResult, OptionalMoveBaseExecutionResult>, result_opt = execute_non_reference_run(isolate, module, module_object, exported_main));
    if !optional_2::<ExecutionResult, OptionalMoveBaseExecutionResult>::to_bool(result_opt) {
        // The execution of non-reference run can fail if it runs OOM during
        // instantiation or overflows the stack.
        return -1;
    }
    let result =
        optional_2::<ExecutionResult, OptionalMoveBaseExecutionResult>::deref_mut(result_opt) as *const ExecutionResult;
    // Also the second run can hit nondeterminism which was not hit before (when
    // growing memory). In that case, do not compare results.
    // TODO(384781857): Due to nondeterminism, the second run could even not
    // terminate. If this happens often enough we should do something about this.
    if WasmEngine::clear_nondeterminism() {
        return -1;
    }
    if !eq_i8(ref_result.exception, std::ptr::null_mut::<rt::c_void>())
        != !eq_i8((*result).exception, std::ptr::null_mut::<rt::c_void>())
        || (ref_result.exception.to_bool_i8() && strcmp(ref_result.exception.get(), (*result).exception.get()) != 0)
    {
        fatal!(
            c"Exception mismatch! Expected: <%s>; got: <%s>".as_ptr(),
            if ref_result.exception.to_bool_i8() { ref_result.exception.get() } else { c"<no exception>".as_ptr() },
            if (*result).exception.to_bool_i8() { (*result).exception.get() } else { c"<no exception>".as_ptr() }
        );
    }
    if !(*result).exception.to_bool_i8() {
        check_eq!(ref_result.result, (*result).result, c"ref_result.result == result.result");
    }
    let instance_data = WasmInstanceObject::trusted_data(
        (*result).instance.arrow().arrow().arrow(),
        IsolateForSandbox::new::<Isolate>(isolate),
    );
    let ref_instance_data = WasmInstanceObject::trusted_data(
        ref_result.instance.arrow().arrow().arrow(),
        IsolateForSandbox::new::<Isolate>(isolate),
    );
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
        c"\nMismatch detected in global variables, memories or tables - rerunning with tracing enabled.\n".as_ptr(),
        rt::va!(),
    );
    let should_trace_globals = !globals_match;
    let should_trace_memory = !memories_match;
    // Disable module cache so that the module is actually recompiled and the
    // runtime calls for tracing are generated.
    rt::object!(
        no_native_module_cache = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).wasm_native_module_cache, false)
    );
    rt::object!(
        trace_globals_scope =
            FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).trace_wasm_globals, should_trace_globals)
    );
    rt::object!(
        trace_memory_scope =
            FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).trace_wasm_memory, should_trace_memory)
    );
    let traces = get_wasm_traces_for_testing();
    // This flag makes sure the runtime functions store the traces instead of
    // printing them to stdout.
    (*traces).should_store_trace = true;
    if Isolate::has_exception(isolate) {
        Isolate::clear_exception(isolate);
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
    rt::scoped!(
        VectorMemoryTraceEntry,
        ref_memory_trace = VectorMemoryTraceEntry::new_move(&raw mut (*traces).memory_trace)
    );
    rt::scoped!(
        VectorGlobalTraceEntry,
        ref_global_trace = VectorGlobalTraceEntry::new_move(&raw mut (*traces).global_trace)
    );
    // Reset the vectors to store the traces for the actual run.
    VectorMemoryTraceEntry::clear(&raw mut (*traces).memory_trace);
    VectorGlobalTraceEntry::clear(&raw mut (*traces).global_trace);
    let module_object_traced: DirectHandle<WasmModuleObject>;
    {
        rt::object!(thrower = ErrorThrower::construct(isolate, c"ExecuteAgainstReference (traced compile)".as_ptr()));
        let enabled_features = WasmEnabledFeatures::from_isolate(isolate);
        let maybe_module: MaybeDirectHandle<WasmModuleObject> = {
            rt::temp!(t, CompileTimeImports);
            rt::temp!(t_3, UniqueArray<u8>);
            rt::temp!(t_2, UniqueArray<u8, *const u8>);
            WasmEngine::sync_compile(
                get_wasm_engine(),
                isolate,
                enabled_features,
                {
                    compile_time_imports_for_fuzzing(t.p());
                    t.live()
                },
                thrower,
                {
                    UniqueArray::<u8, *const u8>::construct_2(t_2.p(), {
                        unique_copy_of::<u8, ConstVector<u8>, ConstVector<u8>>(t_3.p(), wire_bytes);
                        t_3.live()
                    });
                    t_2.live()
                },
                basic_string_view::<i8, CharTraitsI8>::new(),
                MaybeDirectHandle::<Map>::new(),
            )
        };
        module_object_traced = maybe_module.to_handle_checked();
        check!(!ErrorThrower::error(thrower), c"!thrower.error()");
    }
    rt::object!(optional_2<ExecutionResult, OptionalMoveBaseExecutionResult>, result_traced_opt = execute_non_reference_run(isolate, module, module_object_traced, exported_main));
    rt::check!(
        optional_2::<ExecutionResult, OptionalMoveBaseExecutionResult>::to_bool(result_traced_opt),
        v8_fatal,
        c"result_traced_opt"
    );
    let result_traced = optional_2::<ExecutionResult, OptionalMoveBaseExecutionResult>::deref_mut(result_traced_opt)
        as *const ExecutionResult;
    let instance_data_traced = WasmInstanceObject::trusted_data(
        (*result_traced).instance.arrow().arrow().arrow(),
        IsolateForSandbox::new::<Isolate>(isolate),
    );
    let ref_instance_data_traced = WasmInstanceObject::trusted_data(
        ref_result_traced.instance.arrow().arrow().arrow(),
        IsolateForSandbox::new::<Isolate>(isolate),
    );
    let globals_match_traced =
        self::globals_match(isolate, module, instance_data_traced, ref_instance_data_traced, false);
    let memories_match_traced =
        self::memories_match(isolate, module, instance_data_traced, ref_instance_data_traced, false);
    if globals_match_traced && memories_match_traced {
        fatal!(c"Mismatch disappeared when re-running with tracing enabled.");
    }
    rt::scoped!(
        VectorMemoryTraceEntry,
        memory_trace = VectorMemoryTraceEntry::new_move(&raw mut (*traces).memory_trace)
    );
    rt::scoped!(
        VectorGlobalTraceEntry,
        global_trace = VectorGlobalTraceEntry::new_move(&raw mut (*traces).global_trace)
    );
    if should_trace_memory {
        rt::object!(ss = basic_ostringstream::construct());
        print_str(ss as *mut basic_ostream, c"\nMemory trace.\n".as_ptr());
        compare_and_print_memory_traces(
            &raw mut memory_trace,
            &raw mut ref_memory_trace,
            CppGCManagedPtr::<NativeModule>::raw(&raw mut native_module),
            ss as *mut basic_ostream,
        );
        {
            rt::temp!(t, basic_string<i8>);
            OS::print_error(
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str({
                    basic_ostringstream::str(t.p(), ss);
                    t.live()
                })),
            );
        }
    }
    if should_trace_globals {
        rt::object!(ss = basic_ostringstream::construct());
        print_str(ss as *mut basic_ostream, c"\nGlobal trace.\n".as_ptr());
        compare_and_print_global_traces(
            &raw mut global_trace,
            &raw mut ref_global_trace,
            CppGCManagedPtr::<NativeModule>::raw(&raw mut native_module),
            ss as *mut basic_ostream,
        );
        {
            rt::temp!(t, basic_string<i8>);
            OS::print_error(
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str({
                    basic_ostringstream::str(t.p(), ss);
                    t.live()
                })),
            );
        }
    }
    if !tables_match {
        OS::print_error(c"\nTracing for tables is not implemented yet.".as_ptr(), rt::va!());
    }
    fatal!(c"Execution mismatch. Tracing has been printed.")
}

pub unsafe fn generate_test_case(isolate: *mut Isolate, wire_bytes: ModuleWireBytes, compiles: bool) {
    rt::object!(os = StdoutStream::construct());
    generate_test_case_stdout_stream(
        os,
        isolate,
        wire_bytes,
        compiles,
        false,
        basic_string_view::<i8, CharTraitsI8> { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData },
    );
    basic_ostream::flush(os as *mut basic_ostream);
}

pub unsafe fn generate_test_case_stdout_stream(
    os: *mut StdoutStream,
    isolate: *mut Isolate,
    wire_bytes: ModuleWireBytes,
    compiles: bool,
    emit_call_main: bool,
    extra_flags: basic_string_view<i8, CharTraitsI8>,
) {
    // Libfuzzer sometimes runs a test twice (for detecting memory leaks), and in
    // this case we do not want multiple outputs by this function.
    // Similarly if we explicitly execute the same test multiple times (via
    // `-runs=N`).
    if AtomicBaseBool::exchange(DID_OUTPUT_BEFORE.p() as *mut AtomicBaseBool, true, MEMORY_ORDER_SEQ_CST) {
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
            &raw mut unused_detected_features
        )
    );
    check_with_msg_2!(
        Result::<shared_ptr<WasmModule>>::ok(module_res),
        <basic_string<i8>>::c_str(WasmError::message(Result::<shared_ptr<WasmModule>>::error(module_res)))
    );
    let module = (*Result::<shared_ptr<WasmModule>>::value(module_res)).get();
    check_not_null!(module, c"(module) != nullptr");
    rt::object!(allocator = AccountingAllocator::construct());
    rt::object!(zone = Zone::construct(allocator, c"constant expression zone".as_ptr()));
    rt::object!(out = MultiLineStringBuilder::construct());
    rt::object!(names = NamesProvider::construct(module, wire_bytes.module_bytes()));
    rt::object!(disassembler = MjsunitModuleDis::construct(out, module, names, wire_bytes, allocator, !compiles));
    MjsunitModuleDis::print_module(disassembler, extra_flags, emit_call_main);
    let offsets = false; // Not supported by MjsunitModuleDis.
    MultiLineStringBuilder::write_to(
        out,
        os as *mut basic_ostream,
        offsets,
        std::ptr::null_mut::<VectorU32Allocator>(),
    );
}

/// Libfuzzer sometimes runs a test twice (for detecting memory leaks), and in
/// this case we do not want multiple outputs by this function.
/// Similarly if we explicitly execute the same test multiple times (via
/// `-runs=N`).
pub static DID_OUTPUT_BEFORE: rt::Global<atomic<bool, AtomicBaseBool>> = rt::Global::zeroed();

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
pub unsafe fn add_dummy_types_to_type_canonicalizer(isolate: *mut Isolate) {
    let type_count = TypeCanonicalizer::get_current_number_of_types(get_type_canonicalizer());
    let is_valid: bool = {
        rt::temp!(t, CompileTimeImports);
        WasmEngine::sync_validate(
            get_wasm_engine(),
            isolate,
            WasmEnabledFeatures::new(),
            {
                compile_time_imports_for_fuzzing(t.p());
                t.live()
            },
            vector_of_array_ref::<u8, 28>(DUMMY_MODULE_WIRE_BYTES.p()).to_u8_vector(),
        )
    };
    check!(is_valid, c"is_valid");
    // As the types are reset on each run by the fuzzer, the validation should
    // have added new types to the TypeCanonicalizer.
    check_gt_2!(
        TypeCanonicalizer::get_current_number_of_types(get_type_canonicalizer()),
        type_count,
        c"GetTypeCanonicalizer()->GetCurrentNumberOfTypes() > type_count"
    );
}

/// On the first call, enables all staged wasm features and experimental features
/// that are ready for fuzzing. All subsequent calls are no-ops. This avoids race
/// conditions with threads reading the flags. Fuzzers are executed in their own
/// process anyway, so this should not interfere with anything.
pub unsafe fn enable_experimental_wasm_features(isolate: *mut v8_isolate::Isolate) {
    // Call the constructor exactly once (per process!). The compiler will
    // properly synchronize this.
    if ONE_TIME_ENABLE_EXPERIMENTAL_FEATURES_GUARD.begin() {
        *ONE_TIME_ENABLE_EXPERIMENTAL_FEATURES.p() = EnableExperimentalWasmFeatures::new(isolate);
        ONE_TIME_ENABLE_EXPERIMENTAL_FEATURES_GUARD.end();
    }
    // Ensure that within the same process we always pass the same isolate. You
    // would get surprising results otherwise.
    let _cmp = cmp_eq_impl_ptr_7::<v8_isolate::Isolate>((*ONE_TIME_ENABLE_EXPERIMENTAL_FEATURES.p()).isolate, isolate);
    rt::check!(_cmp, v8_fatal, c"one_time_enable_experimental_features.isolate == isolate");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnableExperimentalWasmFeatures {
    pub isolate: *const v8_isolate::Isolate,
}

impl EnableExperimentalWasmFeatures {
    #[inline]
    pub unsafe fn new(isolate: *mut v8_isolate::Isolate) -> Self {
        let this = Self { isolate: isolate };
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).wasm_stringref, true);
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).wasm_imported_strings_utf8, true);
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).wasm_acquire_release, true);
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).wasm_compact_imports, true);
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).wasm_custom_descriptors, true);
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).wasm_wide_arithmetic, true);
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
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).wasm_custom_descriptors, true);
        // Fuzz revectorization, which is otherwise still considered experimental.
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).wasm_revectorize, true);
        // Enforce implications from enabling features.
        FlagList::enforce_flag_implications();
        // Last, install any conditional features. Implications are handled
        // implicitly.
        v8_isolate::Isolate::install_conditional_features(isolate, v8_isolate::Isolate::get_current_context(isolate));
        this
    }
}

/// Call the constructor exactly once (per process!). The compiler will
/// properly synchronize this.
pub static ONE_TIME_ENABLE_EXPERIMENTAL_FEATURES: rt::Global<EnableExperimentalWasmFeatures> = rt::Global::zeroed();

pub static ONE_TIME_ENABLE_EXPERIMENTAL_FEATURES_GUARD: rt::StaticGuard = rt::StaticGuard::new();

/// Clear the type canonicalizer storage and re-add the dummy types.
pub unsafe fn reset_type_canonicalizer(isolate: *mut v8_isolate::Isolate) {
    let i_isolate = isolate as *mut Isolate;
    // Make sure that there are no NativeModules left referencing the canonical
    // types. Collecting NativeModules can require two rounds of GC.
    let mut i: i32 = 0;
    while i < 2 && WasmEngine::native_module_count(get_wasm_engine()) != 0 {
        {
            // We need to invoke GC without stack, otherwise the native module may
            // survive.
            rt::object!(
                no_stack_scanning =
                    DisableConservativeStackScanningScopeForTesting::construct(Isolate::heap(i_isolate))
            );
            v8_isolate::Isolate::request_garbage_collection_for_testing(
                isolate,
                GarbageCollectionType::FullGarbageCollection,
            );
        }
        i += 1;
    }
    TypeCanonicalizer::empty_storage_for_testing(get_type_canonicalizer());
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
    pub unsafe fn fuzz_wasm_module(this: *mut Self, mut data: ConstVector<u8>, require_valid: bool) -> i32 {
        let support = FuzzerSupport::get();
        let isolate = FuzzerSupport::get_isolate(support);
        // Strictly enforce the input size limit. Note that setting "max_len" on the
        // fuzzer target is not enough, since different fuzzers are used and not all
        // respect that limit.
        if data.size() > ((**(this as *const *const WasmExecutionFuzzerVtable)).max_input_size)(this) {
            return -1;
        }
        let i_isolate = isolate as *mut Isolate;
        let _isolate_scope = rt::scoped(IsolateScope::new(isolate));
        let _handle_scope = rt::scoped(v8_local_handle::HandleScope::new(isolate));
        rt::object!(context_scope = ContextScope::construct(FuzzerSupport::get_context(support)));
        // We explicitly enable staged WebAssembly features here to increase fuzzer
        // coverage. For libfuzzer fuzzers it is not possible that the fuzzer enables
        // the flag by itself.
        enable_experimental_wasm_features(isolate);
        // Allow mixed old and new EH instructions in the same module for fuzzing, to
        // help us test the interaction between the two EH proposals without requiring
        // multiple modules.
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).wasm_allow_mixed_eh_for_testing, true);
        rt::object!(allocator = AccountingAllocator::construct());
        rt::object!(zone = Zone::construct(allocator, c"FuzzWasmModule".as_ptr()));
        // The first byte specifies which flags are set.
        let mut flags_byte = if data.empty() { 0i32 } else { *data.index(0) as i32 } as u8;
        if !data.empty() {
            ConstVector::<u8>::add_assign(&raw mut data, 1);
        }
        // Enable Wasm type assertions half the time.
        let assert_types = (flags_byte & 1) != 0;
        flags_byte >>= 1;
        rt::object!(
            assert_types_scope = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).wasm_assert_types, assert_types)
        );
        // Enable rescheduling of operations in the Turboshaft graph half the time.
        let turbofan_random_rescheduling = (flags_byte & 1) != 0;
        flags_byte >>= 1;
        rt::object!(
            rescheduling_scope = FlagScope::<bool>::construct(
                &raw mut (*V8_FLAGS.p()).wasm_random_rescheduling,
                turbofan_random_rescheduling
            )
        );
        // The next byte specifies some internal configuration, like which function
        // is compiled with which compiler.
        let mut configuration_byte = if data.empty() { 0i32 } else { *data.index(0) as i32 } as u8;
        if !data.empty() {
            ConstVector::<u8>::add_assign(&raw mut data, 1);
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
                FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tier_mask_for_testing, tier_mask as i32)
        );
        rt::object!(
            debug_mask_scope =
                FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_debug_mask_for_testing, debug_mask as i32)
        );
        let mut buffer = ZoneBuffer::new(zone, ZoneBuffer::INITIAL_SIZE);
        if !((**(this as *const *const WasmExecutionFuzzerVtable)).generate_module)(
            this,
            i_isolate,
            zone,
            data,
            &raw mut buffer,
        ) {
            return -1;
        }
        sync_compile_and_execute_against_reference(
            isolate,
            vector_of_ref::<ZoneBuffer, Vector<u8>, *mut u8>(&raw mut buffer).to_u8_vector(),
            require_valid,
        )
    }
}

pub unsafe fn sync_compile_and_execute_against_reference(
    isolate: *mut v8_isolate::Isolate,
    wire_bytes: ConstVector<u8>,
    require_valid: bool,
) -> i32 {
    let i_isolate = isolate as *mut Isolate;
    // Clear recursive groups: The fuzzer creates random types in every run. These
    // are saved as recursive groups as part of the type canonicalizer, but types
    // from previous runs just waste memory.
    reset_type_canonicalizer(isolate);
    // Clear any exceptions from a prior run.
    if Isolate::has_exception(i_isolate) {
        Isolate::clear_exception(i_isolate);
    }
    rt::object!(try_catch = TryCatch::construct(isolate));
    let _scope = rt::scoped(HandleScope::new(i_isolate));
    let enabled_features = WasmEnabledFeatures::from_isolate(i_isolate);
    let valid: bool = {
        rt::temp!(t, CompileTimeImports);
        WasmEngine::sync_validate(
            get_wasm_engine(),
            i_isolate,
            enabled_features,
            {
                compile_time_imports_for_fuzzing(t.p());
                t.live()
            },
            wire_bytes,
        )
    };
    if (*V8_FLAGS.p()).wasm_fuzzer_gen_test.to_bool() {
        generate_test_case(i_isolate, ModuleWireBytes::new(wire_bytes), valid);
    }
    rt::object!(eager_compile = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).wasm_lazy_compilation, false));
    // We want to keep dynamic tiering enabled because that changes the code
    // Liftoff generates as well as optimizing compilers' behavior (especially
    // around inlining). We switch it to synchronous mode to avoid the
    // nondeterminism of background jobs finishing at random times.
    rt::object!(sync_tier_up = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).wasm_sync_tier_up, true));
    rt::object!(thrower = ErrorThrower::construct(i_isolate, c"WasmFuzzerSyncCompile".as_ptr()));
    let compiled_module: MaybeDirectHandle<WasmModuleObject> = {
        rt::temp!(t, CompileTimeImports);
        rt::temp!(t_2, UniqueArray<u8>);
        rt::temp!(t_3, UniqueArray<u8, *const u8>);
        WasmEngine::sync_compile(
            get_wasm_engine(),
            i_isolate,
            enabled_features,
            {
                compile_time_imports_for_fuzzing(t.p());
                t.live()
            },
            thrower,
            {
                UniqueArray::<u8, *const u8>::construct_2(t_3.p(), {
                    unique_copy_of::<u8, ConstVector<u8>, ConstVector<u8>>(t_2.p(), wire_bytes);
                    t_2.live()
                });
                t_3.live()
            },
            basic_string_view::<i8, CharTraitsI8>::new(),
            MaybeDirectHandle::<Map>::new(),
        )
    };
    check_eq_4!(valid, !compiled_module.is_null(), c"valid == !compiled_module.is_null()");
    check_eq_4!(!valid, ErrorThrower::error(thrower), c"!valid == thrower.error()");
    if require_valid && !valid {
        fatal!(c"Generated module should validate, but got: %s".as_ptr(), ErrorThrower::error_msg(thrower));
    }
    ErrorThrower::reset(thrower);
    // Do not execute invalid modules, and return `-1` to avoid adding them to the
    // corpus. Even though invalid modules are also somewhat interesting to fuzz,
    // we will get them often enough via mutations, so we do not add them to the
    // corpus.
    if !valid {
        return -1;
    }
    execute_against_reference(i_isolate, compiled_module.to_handle_checked(), DEFAULT_MAX_FUZZER_EXECUTED_INSTRUCTIONS)
}
