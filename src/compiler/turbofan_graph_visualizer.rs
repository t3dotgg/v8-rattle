// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turbofan-graph-visualizer.cc, src/compiler/turbofan-graph-visualizer.h

use crate::imports::strcmp;
use crate::include::v8_platform::Platform;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::unique_ptr::unique_ptr_i8_array;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__ostream::basic_ostream::{
    op_shl_char_traits_i8, op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream, ostream_vtable,
};
use crate::lib::fstream::{filebuf, ofstream};
use crate::lib::ios::{ios, ios_base, ios_vtable};
use crate::lib::regex::{ECMAScript, match_default, regex, regex_replace_regex_traits_i8_febd};
use crate::lib::span::span_i8;
use crate::lib::sstream::{ostringstream, stringstream};
use crate::lib::string::string;
use crate::src::base::bit_field::{AddressingModeField, ArchOpcodeField, FlagsConditionField, FlagsModeField};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::platform::OS;
use crate::src::base::string_format::JSONEscaped;
use crate::src::base::strings::SNPrintF;
use crate::src::base::vector::{Vector_WasmInliningPosition, Vector_const_u8};
use crate::src::codegen::machine_type::{IsFloatingPoint, MachineReprToString};
use crate::src::codegen::optimized_compilation_info::{
    OptimizedCompilationInfo, OptimizedCompilationInfo_InlinedFunctionHolder,
};
use crate::src::codegen::register_base::{
    RegisterBase_Register_16, RegisterBase_XMMRegister_16, op_shl_Register_const_i8_ptr,
    op_shl_XMMRegister_const_i8_ptr, op_shl_YMMRegister_const_i8_ptr,
};
use crate::src::codegen::source_position::SourcePosition;
use crate::src::codegen::x64::register_x64::YMMRegister;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::kMaxInt;
use crate::src::compiler::all_nodes::AllNodes;
use crate::src::compiler::backend::instruction::{
    AllocatedOperand, ConstantOperand, ImmediateOperand, Instruction, InstructionBlock, InstructionOperand,
    InstructionSequence, LocationOperand, MoveOperands, ParallelMove, PhiInstruction, RpoNumber, UnallocatedOperand,
    op_shl_AddressingMode_ref, op_shl_ArchOpcode_ref, op_shl_FlagsCondition_ref, op_shl_FlagsMode_ref,
    op_shl_Instruction_ref, op_shl_RpoNumber_ref,
};
use crate::src::compiler::backend::instruction_codes::{kFlags_none, kMode_None};
use crate::src::compiler::backend::register_allocator::{
    LifetimePosition, LiveRange, LiveRangeBundle, RegisterAllocationData, SpillRange, TopLevelLiveRange,
    UseIntervalVector, UsePosition,
};
use crate::src::compiler::compiler_source_position_table::SourcePositionTable;
use crate::src::compiler::node::{Node, Node_Inputs_const_iterator};
use crate::src::compiler::node_origin_table::{NodeOrigin, NodeOriginTable};
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcode;
use crate::src::compiler::operator::{Operator, operator_print_verbosity};
use crate::src::compiler::operator_properties::OperatorProperties;
use crate::src::compiler::schedule::{BasicBlock, Schedule};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_types::Type;
use crate::src::copies::lib::__algorithm::replace::replace___wrap_iter_i8_ptr_i8;
use crate::src::copies::lib::__optional::optional::{__Cr_optional_Type_d4014, optional_ModuleWireBytes};
use crate::src::copies::lib::__ostream::basic_ostream::endl_i8_char_traits_i8;
use crate::src::copies::lib::__utility::pair::{get_0_efdf, get_1_267a};
use crate::src::copies::lib::__vector::vector::{
    vector_Handle_SharedFunctionInfo, vector_InlinedFunctionHolder, vector_WasmFunction, vector_i32, vector_u32,
};
use crate::src::copies::lib::array::array_i8_256;
use crate::src::copies::lib::fstream::ofstream_vtable;
use crate::src::copies::lib::stack::stack_Node_ptr_ZoneDeque_Node_ptr;
use crate::src::copies::lib::unordered_map::{__hash_map_iterator_bed7, unordered_map_i32_usize};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::handles::handles::{
    DirectHandle_BytecodeArray, DirectHandle_Script, DirectHandle_SharedFunctionInfo, Handle_SharedFunctionInfo,
    direct_handle_Script_Tagged_Script_Isolate_ptr_140,
};
use crate::src::init::v8::V8;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::{Cast_Script_HeapObject_Tagged, Cast_String__Object_Tagged, Cast_String__c240};
use crate::src::objects::heap_object::{HeapObject, IsScript_Tagged_HeapObject, IsString};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::oddball_predicates::IsUndefined_Tagged_HeapObject;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::string::{String_, SubStringRange, SubStringRange_iterator};
use crate::src::objects::tagged::{Tagged_FeedbackVector, Tagged_Object};
use crate::src::objects::tagged_impl::Print_1_usize_ostream_ref;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::utils::ostreams::{AsEscapedUC16ForJSON, op_shl_AsEscapedUC16ForJSON_ref};
use crate::src::wasm::compilation_environment::{WireBytesStorage, WireBytesStorage_vtable};
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_disassembler::{DisassembleFunction, DisassembleFunction_Vector_const_u8};
use crate::src::wasm::wasm_module::{WasmFunction, WasmModule};
use crate::src::wasm::wasm_objects::{WasmExportedFunctionData, WasmTrustedInstanceData};
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{
    IntVector, ZoneStack_Node_ptr, ZoneVector_MoveOperands_ptr, ZoneVector_PhiInstruction_ptr, ZoneVector_RpoNumber,
    ZoneVector_TopLevelLiveRange_ptr, ZoneVector_u8, internal_ZoneVector_BasicBlock_ptr_6b328,
    internal_ZoneVector_Node_ptr_45226,
};

pub unsafe fn get_cached_trace_turbo_filename(info: *mut OptimizedCompilationInfo) -> *const i8 {
    if OptimizedCompilationInfo::trace_turbo_filename(info).is_null() {
        OptimizedCompilationInfo::set_trace_turbo_filename(
            info,
            GetVisualizerLogFileName(
                info,
                (*v8_flags.p()).trace_turbo_path.to_i8_ptr(),
                std::ptr::null::<i8>(),
                c"json".as_ptr(),
            ),
        );
    }
    OptimizedCompilationInfo::trace_turbo_filename(info)
}

impl TurboJsonFile {
    pub unsafe fn ctor(this: *mut Self, info: *mut OptimizedCompilationInfo, mode: u32) {
        ios::ctor((this as *mut u8).add(176) as *mut ios);
        Self::ctor_base(this, TurboJsonFile_VTT.p() as *const *const rt::Table, info, mode);
    }

    pub unsafe fn ctor_base(
        this: *mut Self,
        vtt: *const *const rt::Table,
        info: *mut OptimizedCompilationInfo,
        mode: u32,
    ) {
        ofstream::ctor_base_i8_ptr(this as *mut ofstream, vtt.add(1), get_cached_trace_turbo_filename(info), mode);
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(5);
    }

    pub unsafe fn dtor(this: *mut Self) {
        Self::dtor_base(this, TurboJsonFile_VTT.p() as *const *const rt::Table);
        ios::dtor((this as *mut u8).add(176) as *mut ios);
    }

    pub unsafe fn dtor_base(this: *mut Self, vtt: *const *const rt::Table) {
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(5);
        ostream::flush(this as *mut ostream);
        ofstream::dtor_base(this as *mut ofstream, vtt.add(1));
    }
}

impl TurboCfgFile {
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        ios::ctor((this as *mut u8).add(176) as *mut ios);
        Self::ctor_base(this, TurboCfgFile_VTT.p() as *const *const rt::Table, isolate);
    }

    pub unsafe fn ctor_base(this: *mut Self, vtt: *const *const rt::Table, isolate: *mut Isolate) {
        {
            rt::temp!(t_1, string);
            ofstream::ctor_base_i8_ptr(
                this as *mut ofstream,
                vtt.add(1),
                string::c_str({
                    Isolate::GetTurboCfgFileName(t_1.p(), isolate);
                    t_1.live()
                }),
                ios_base::app,
            );
        }
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(5);
    }

    pub unsafe fn dtor(this: *mut Self) {
        Self::dtor_base(this, TurboCfgFile_VTT.p() as *const *const rt::Table);
        ios::dtor((this as *mut u8).add(176) as *mut ios);
    }

    pub unsafe fn dtor_base(this: *mut Self, vtt: *const *const rt::Table) {
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(5);
        ostream::flush(this as *mut ostream);
        ofstream::dtor_base(this as *mut ofstream, vtt.add(1));
    }
}

pub unsafe fn op_shl_SourcePositionAsJSON_ref(out: *mut ostream, asJSON: *const SourcePositionAsJSON) -> *mut ostream {
    SourcePosition::PrintJson((*asJSON).sp, out);
    out
}

pub unsafe fn op_shl_NodeOriginAsJSON_ref(out: *mut ostream, asJSON: *const NodeOriginAsJSON) -> *mut ostream {
    NodeOrigin::PrintJson((*asJSON).no, out);
    out
}

pub unsafe fn JsonPrintBytecodeSource(
    os: *mut ostream,
    source_id: i32,
    mut function_name: unique_ptr_i8_array,
    bytecode_array: DirectHandle_BytecodeArray,
    feedback_vector: Tagged_FeedbackVector,
) {
    let _function_name = rt::guard(&raw mut function_name);
    op_shl_char_traits_i8_i8_ptr(
        ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c"\"".as_ptr()), source_id),
        c"\" : {".as_ptr(),
    );
    ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c"\"sourceId\": ".as_ptr()), source_id);
    op_shl_char_traits_i8_i8_ptr(
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(os, c", \"functionName\": \"".as_ptr()),
            function_name.get(),
        ),
        c"\"".as_ptr(),
    );
    op_shl_char_traits_i8_i8_ptr(os, c", \"bytecodeSource\": ".as_ptr());
    BytecodeArray::PrintJson(bytecode_array.op_arrow().op_arrow().op_arrow(), os);
    op_shl_char_traits_i8_i8_ptr(os, c", \"feedbackVector\": \"".as_ptr());
    if !feedback_vector.base.is_null() {
        rt::large!(stream, stringstream);
        stringstream::ctor(stream);
        let _stream = rt::guard(stream);
        Print_1_usize_ostream_ref(feedback_vector.base.base, (stream as *mut u8).add(16) as *mut ostream);
        let mut newlines_re = rt::room!(regex);
        regex::ctor_i8_ptr(&raw mut newlines_re, c"\n+".as_ptr(), ECMAScript);
        let _newlines_re = rt::guard(&raw mut newlines_re);
        {
            rt::temp!(t_2, string);
            rt::temp!(t_1, string);
            regex_replace_regex_traits_i8_febd(
                t_1.p(),
                {
                    stringstream::str__const(t_2.p(), stream);
                    t_2.live()
                },
                &raw const newlines_re,
                c"\\n".as_ptr(),
                match_default,
            );
            op_shl_i8_char_traits_i8_allocator_i8(os, t_1.live())
        };
    }
    op_shl_char_traits_i8_i8_ptr(os, c"\"}".as_ptr());
}

pub unsafe fn JsonPrintFunctionSource(
    os: *mut ostream,
    source_id: i32,
    mut function_name: unique_ptr_i8_array,
    script: DirectHandle_Script,
    isolate: *mut Isolate,
    shared: DirectHandle_SharedFunctionInfo,
    with_key: bool,
) {
    let _function_name = rt::guard(&raw mut function_name);
    if with_key {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c"\"".as_ptr()), source_id),
            c"\" : ".as_ptr(),
        );
    }
    op_shl_char_traits_i8_i8_ptr(os, c"{ ".as_ptr());
    ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c"\"sourceId\": ".as_ptr()), source_id);
    op_shl_char_traits_i8_i8_ptr(
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(os, c", \"functionName\": \"".as_ptr()),
            function_name.get(),
        ),
        c"\" ".as_ptr(),
    );
    let mut start: i32 = 0;
    let mut end: i32 = 0;
    if !script.is_null() && !IsUndefined_Tagged_HeapObject(script.op_deref().base) && !shared.is_null() {
        let source_name = Script::name(script.op_arrow().op_arrow().op_arrow());
        op_shl_char_traits_i8_i8_ptr(os, c", \"sourceName\": \"".as_ptr());
        if IsString(source_name) {
            rt::large!(escaped_name, ostringstream);
            ostringstream::ctor(escaped_name);
            let _escaped_name = rt::guard(escaped_name);
            op_shl_char_traits_i8_i8_ptr(
                escaped_name as *mut ostream,
                rt::scoped(String_::ToCString(
                    Cast_String__Object_Tagged(source_name, SourceLocation::CurrentIfDebug()).op_arrow(),
                    std::ptr::null_mut::<usize>(),
                ))
                .0
                .get(),
            );
            {
                rt::temp!(t_1, JSONEscaped);
                JSONEscaped::ctor_ostringstream_ref(t_1.p(), escaped_name);
                crate::src::base::string_format::op_shl(os, t_1.live())
            };
        }
        op_shl_char_traits_i8_i8_ptr(os, c"\"".as_ptr());
        start = SharedFunctionInfo::StartPosition(shared.op_arrow().op_arrow().op_arrow());
        end = SharedFunctionInfo::EndPosition(shared.op_arrow().op_arrow().op_arrow());
        op_shl_char_traits_i8_i8_ptr(os, c", \"sourceText\": \"".as_ptr());
        if !IsUndefined_Tagged_HeapObject(Script::source(script.op_arrow().op_arrow().op_arrow()).base) {
            let no_gc = DisallowGarbageCollection::new();
            let len: i32 = SharedFunctionInfo::EndPosition(shared.op_arrow().op_arrow().op_arrow()).wrapping_sub(start);
            let mut source = SubStringRange::new(
                Cast_String__c240(
                    Script::source(script.op_arrow().op_arrow().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
                &raw const no_gc,
                start,
                len,
            );
            {
                let mut begin_1 = rt::room!(SubStringRange_iterator);
                SubStringRange::begin(&raw mut begin_1, &raw mut source);
                let mut end_1 = rt::room!(SubStringRange_iterator);
                SubStringRange::end(&raw mut end_1, &raw mut source);
                while SubStringRange_iterator::op_ne(&raw const begin_1, &raw const end_1) {
                    let c = SubStringRange_iterator::op_deref(&raw mut begin_1);
                    op_shl_AsEscapedUC16ForJSON_ref(os, &AsEscapedUC16ForJSON::new(c));
                    SubStringRange_iterator::op_inc(&raw mut begin_1);
                }
            }
        } else if SharedFunctionInfo::HasWasmExportedFunctionData(
            shared.op_arrow().op_arrow().op_arrow(),
            IsolateForSandbox::new_Isolate(isolate),
        ) {
            let function_data =
                SharedFunctionInfo::wasm_exported_function_data(shared.op_arrow().op_arrow().op_arrow());
            let native_module = WasmTrustedInstanceData::native_module(
                WasmExportedFunctionData::instance_data(function_data.op_arrow()).op_arrow(),
            );
            let module = NativeModule::module(native_module);
            rt::large!(str_, ostringstream);
            ostringstream::ctor(str_);
            let _str = rt::guard(str_);
            DisassembleFunction(
                module,
                WasmExportedFunctionData::function_index(function_data.op_arrow()),
                NativeModule::wire_bytes(native_module),
                NativeModule::GetNamesProvider(native_module),
                str_ as *mut ostream,
            );
            {
                rt::temp!(t_2, JSONEscaped);
                JSONEscaped::ctor_ostringstream_ref(t_2.p(), str_);
                crate::src::base::string_format::op_shl(os, t_2.live())
            };
        }
        op_shl_char_traits_i8_i8_ptr(os, c"\"".as_ptr());
    } else {
        op_shl_char_traits_i8_i8_ptr(os, c", \"sourceName\": \"\"".as_ptr());
        op_shl_char_traits_i8_i8_ptr(os, c", \"sourceText\": \"\"".as_ptr());
    }
    ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c", \"startPosition\": ".as_ptr()), start);
    ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c", \"endPosition\": ".as_ptr()), end);
    op_shl_char_traits_i8_i8_ptr(os, c"}".as_ptr());
}

impl SourceIdAssigner {
    pub unsafe fn GetIdFor(this: *mut Self, shared: Handle_SharedFunctionInfo) -> i32 {
        let mut i: u32 = 0;
        while (i as usize) < vector_Handle_SharedFunctionInfo::size(&raw const (*this).printed_) {
            if (*vector_Handle_SharedFunctionInfo::at(&raw mut (*this).printed_, i as usize))
                .base
                .is_identical_to(shared.base)
            {
                vector_i32::__Cr_push_back_i32_ref_f0add(&raw mut (*this).source_ids_, &mut (i as i32));
                return i as i32;
            }
            i = i.wrapping_add(1);
        }
        let source_id = vector_Handle_SharedFunctionInfo::size(&raw const (*this).printed_) as i32;
        vector_Handle_SharedFunctionInfo::__Cr_push_back_Handle_SharedFunctionInfo_ref_ba46a(
            &raw mut (*this).printed_,
            &raw const shared,
        );
        vector_i32::__Cr_push_back_i32_ref_d2721(&raw mut (*this).source_ids_, &raw const source_id);
        source_id
    }
}

pub unsafe fn JsonPrintInlinedFunctionInfo(
    os: *mut ostream,
    source_id: i32,
    inlining_id: i32,
    h: *const OptimizedCompilationInfo_InlinedFunctionHolder,
) {
    op_shl_char_traits_i8_i8_ptr(
        ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c"\"".as_ptr()), inlining_id),
        c"\" : ".as_ptr(),
    );
    ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c"{ \"inliningId\" : ".as_ptr()), inlining_id);
    ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c", \"sourceId\" : ".as_ptr()), source_id);
    let position = (*h).position.position;
    if position.IsKnown() {
        op_shl_SourcePositionAsJSON_ref(
            op_shl_char_traits_i8_i8_ptr(os, c", \"inliningPosition\" : ".as_ptr()),
            &AsJSON_SourcePosition_ref(&raw const position),
        );
    }
    op_shl_char_traits_i8_i8_ptr(os, c"}".as_ptr());
}

pub unsafe fn JsonPrintAllBytecodeSources(
    os: *mut ostream,
    info: *mut OptimizedCompilationInfo,
    isolate: *mut Isolate,
) {
    op_shl_char_traits_i8_i8_ptr(os, c"\"bytecodeSources\" : {".as_ptr());
    JsonPrintBytecodeSource(
        os,
        -1,
        SharedFunctionInfo::DebugNameCStr(OptimizedCompilationInfo::shared_info(info).op_arrow().op_arrow()),
        DirectHandle_BytecodeArray::new_BytecodeArray(OptimizedCompilationInfo::bytecode_array(info)),
        JSFunction::feedback_vector(OptimizedCompilationInfo::closure(info).op_arrow().op_arrow()),
    );
    let inlined: *const vector_InlinedFunctionHolder = OptimizedCompilationInfo::inlined_functions(info);
    let mut id_assigner = rt::room!(SourceIdAssigner);
    SourceIdAssigner::ctor(
        &raw mut id_assigner,
        vector_InlinedFunctionHolder::size(OptimizedCompilationInfo::inlined_functions(info)),
    );
    let _id_assigner = rt::guard(&raw mut id_assigner);
    let mut id: u32 = 0;
    while (id as usize) < vector_InlinedFunctionHolder::size(inlined) {
        'next: {
            let shared_info = (*vector_InlinedFunctionHolder::op_index_const(inlined, id as usize)).shared_info;
            if SharedFunctionInfo::HasWasmFunctionData(
                shared_info.op_arrow().op_arrow(),
                IsolateForSandbox::new_Isolate(isolate),
            ) {
                break 'next;
            }
            op_shl_char_traits_i8_i8_ptr(os, c", ".as_ptr());
            let source_id = SourceIdAssigner::GetIdFor(&raw mut id_assigner, shared_info);
            // TODO(nicohartmann): We could print some feedback for the inlined
            // functions, too.
            JsonPrintBytecodeSource(
                os,
                source_id,
                SharedFunctionInfo::DebugNameCStr(shared_info.op_arrow().op_arrow()),
                DirectHandle_BytecodeArray::new_BytecodeArray(
                    (*vector_InlinedFunctionHolder::op_index_const(inlined, id as usize)).bytecode_array,
                ),
                Tagged_FeedbackVector::new(),
            );
        }
        id = id.wrapping_add(1);
    }
    op_shl_char_traits_i8_i8_ptr(os, c"}".as_ptr());
}

pub unsafe fn JsonPrintAllSourceWithPositions(
    os: *mut ostream,
    info: *mut OptimizedCompilationInfo,
    isolate: *mut Isolate,
) {
    op_shl_char_traits_i8_i8_ptr(os, c"\"sources\" : {".as_ptr());
    let script: DirectHandle_Script = if OptimizedCompilationInfo::shared_info(info).base.is_null()
        || SharedFunctionInfo::script(OptimizedCompilationInfo::shared_info(info).op_arrow().op_arrow())
            .base
            .op_eq_1_usize(Tagged_Object::new().base)
    {
        DirectHandle_Script::new()
    } else {
        direct_handle_Script_Tagged_Script_Isolate_ptr_140(
            Cast_Script_HeapObject_Tagged(
                SharedFunctionInfo::script(OptimizedCompilationInfo::shared_info(info).op_arrow().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        )
    };
    JsonPrintFunctionSource(
        os,
        -1,
        if OptimizedCompilationInfo::shared_info(info).base.is_null() {
            let p_1 = rt::operator_new(size_of::<[i8; 1]>()) as *mut i8;
            *p_1 = 0;
            unique_ptr_i8_array::new_i8_ptr_496f(p_1)
        } else {
            SharedFunctionInfo::DebugNameCStr(OptimizedCompilationInfo::shared_info(info).op_arrow().op_arrow())
        },
        script,
        isolate,
        DirectHandle_SharedFunctionInfo::new_SharedFunctionInfo(OptimizedCompilationInfo::shared_info(info)),
        true,
    );
    let inlined: *const vector_InlinedFunctionHolder = OptimizedCompilationInfo::inlined_functions(info);
    let mut id_assigner = rt::room!(SourceIdAssigner);
    SourceIdAssigner::ctor(
        &raw mut id_assigner,
        vector_InlinedFunctionHolder::size(OptimizedCompilationInfo::inlined_functions(info)),
    );
    let _id_assigner = rt::guard(&raw mut id_assigner);
    let mut id: u32 = 0;
    while (id as usize) < vector_InlinedFunctionHolder::size(inlined) {
        op_shl_char_traits_i8_i8_ptr(os, c", ".as_ptr());
        let shared = (*vector_InlinedFunctionHolder::op_index_const(inlined, id as usize)).shared_info;
        let source_id = SourceIdAssigner::GetIdFor(&raw mut id_assigner, shared);
        JsonPrintFunctionSource(
            os,
            source_id,
            SharedFunctionInfo::DebugNameCStr(shared.op_arrow().op_arrow()),
            direct_handle_Script_Tagged_Script_Isolate_ptr_140(
                Cast_Script_HeapObject_Tagged(
                    SharedFunctionInfo::script(shared.op_arrow().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            ),
            isolate,
            DirectHandle_SharedFunctionInfo::new_SharedFunctionInfo(shared),
            true,
        );
        id = id.wrapping_add(1);
    }
    op_shl_char_traits_i8_i8_ptr(os, c"}, ".as_ptr());
    op_shl_char_traits_i8_i8_ptr(os, c"\"inlinings\" : {".as_ptr());
    let mut need_comma: bool = false;
    let mut id: u32 = 0;
    while (id as usize) < vector_InlinedFunctionHolder::size(inlined) {
        if need_comma {
            op_shl_char_traits_i8_i8_ptr(os, c", ".as_ptr());
        }
        let source_id = SourceIdAssigner::GetIdAt(&raw const id_assigner, id as usize);
        JsonPrintInlinedFunctionInfo(
            os,
            source_id,
            id as i32,
            vector_InlinedFunctionHolder::op_index_const(inlined, id as usize),
        );
        need_comma = true;
        id = id.wrapping_add(1);
    }
    op_shl_char_traits_i8_i8_ptr(os, c"}".as_ptr());
}

pub unsafe fn JsonPrintAllSourceWithPositionsWasm(
    os: *mut ostream,
    module: *const WasmModule,
    wire_bytes: *const WireBytesStorage,
    positions: Vector_WasmInliningPosition,
) {
    // Filter out duplicate sources. (A single wasm function might be inlined more
    // than once.)
    let mut sources = vector_i32::new();
    let _sources = rt::guard(&raw mut sources);
    let mut source_map = unordered_map_i32_usize::new();
    let _source_map = rt::guard(&raw mut source_map);
    for mut pos in rt::values(positions.begin(), positions.end()) {
        let mut parts = unordered_map_i32_usize::emplace_i32_ref_usize(
            &raw mut source_map,
            &raw mut pos.inlinee_func_index,
            &mut vector_i32::size(&raw const sources),
        );
        let unused_: *mut __hash_map_iterator_bed7 = get_0_efdf(&raw mut parts);
        let inserted: *mut bool = get_1_267a(&raw mut parts);
        if *inserted {
            // The function wasn't inlined yet. Add a new entry to the sources.
            // The hashmap stores the index to the entry in the source map.
            vector_i32::__Cr_push_back_i32_ref_d2721(&raw mut sources, &raw const pos.inlinee_func_index);
        }
    }
    // Print inlining sources.
    op_shl_char_traits_i8_i8_ptr(os, c"\"sources\": {".as_ptr());
    let mut i: usize = 0;
    while i < vector_i32::size(&raw const sources) {
        {
            if i != 0 {
                op_shl_char_traits_i8_i8_ptr(os, c", ".as_ptr());
            }
            let function_id = *vector_i32::op_index(&raw mut sources, i);
            let fct: *const WasmFunction =
                vector_WasmFunction::op_index_const(&raw const (*module).functions, function_id as usize);
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_u32(
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_usize(
                            op_shl_char_traits_i8_i8_ptr(
                                ostream::op_shl_usize(op_shl_char_traits_i8(os, b'"' as i8), i),
                                c"\": {\"sourceId\": ".as_ptr(),
                            ),
                            i,
                        ),
                        c", \"functionName\": \"".as_ptr(),
                    ),
                    (*fct).func_index,
                ),
                c"\", \"sourceName\": \"\", \"sourceText\": \"".as_ptr(),
            );
            let mut module_bytes = Vector_const_u8::new_u8_ptr(std::ptr::null::<u8>(), 0);
            let mut maybe_wire_bytes: optional_ModuleWireBytes =
                ((**(wire_bytes as *const *const WireBytesStorage_vtable)).GetModuleBytes)(wire_bytes);
            if optional_ModuleWireBytes::to_bool(&raw const maybe_wire_bytes) {
                module_bytes = (*optional_ModuleWireBytes::op_arrow(&raw mut maybe_wire_bytes)).module_bytes();
            }
            rt::large!(wasm_str, ostringstream);
            ostringstream::ctor(wasm_str);
            let _wasm_str = rt::guard(wasm_str);
            DisassembleFunction_Vector_const_u8(
                module,
                function_id,
                ((**(wire_bytes as *const *const WireBytesStorage_vtable)).GetCode)(
                    wire_bytes,
                    rt::same_bytes((*fct).code),
                ),
                module_bytes,
                (*fct).code.offset(),
                wasm_str as *mut ostream,
                std::ptr::null_mut::<vector_u32>(),
            );
            {
                rt::temp!(t_1, JSONEscaped);
                JSONEscaped::ctor_ostringstream_ref(t_1.p(), wasm_str);
                op_shl_char_traits_i8_i8_ptr(crate::src::base::string_format::op_shl(os, t_1.live()), c"\"}".as_ptr())
            };
        }
        i = i.wrapping_add(1);
    }
    op_shl_char_traits_i8_i8_ptr(os, c"},\n".as_ptr());
    // Print inlining mappings.
    // This maps the inlining position to the deduplicated source in the sources
    // object generated above.
    op_shl_char_traits_i8_i8_ptr(os, c"\"inlinings\": {".as_ptr());
    let mut i: usize = 0;
    while i < positions.size() {
        if i != 0 {
            op_shl_char_traits_i8_i8_ptr(os, c", ".as_ptr());
        }
        let source_id = (*unordered_map_i32_usize::find(
            &raw mut source_map,
            &raw const (*positions.op_index(i)).inlinee_func_index,
        )
        .op_arrow())
        .second;
        let inlining_pos = (*positions.op_index(i)).caller_pos;
        op_shl_char_traits_i8_i8_ptr(
            op_shl_SourcePositionAsJSON_ref(
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_usize(
                        op_shl_char_traits_i8_i8_ptr(
                            ostream::op_shl_usize(
                                op_shl_char_traits_i8_i8_ptr(
                                    ostream::op_shl_usize(op_shl_char_traits_i8(os, b'"' as i8), i),
                                    c"\": {\"inliningId\": ".as_ptr(),
                                ),
                                i,
                            ),
                            c", \"sourceId\": ".as_ptr(),
                        ),
                        source_id,
                    ),
                    c", \"inliningPosition\": ".as_ptr(),
                ),
                &AsJSON_SourcePosition_ref(&raw const inlining_pos),
            ),
            c"}".as_ptr(),
        );
        i = i.wrapping_add(1);
    }
}

pub unsafe fn GetVisualizerLogFileName(
    info: *mut OptimizedCompilationInfo,
    optional_base_dir: *const i8,
    phase: *const i8,
    suffix: *const i8,
) -> unique_ptr_i8_array {
    let mut filename = array_i8_256 { __elems_: [0; 256] };
    let mut debug_name = OptimizedCompilationInfo::GetDebugName(info);
    let _debug_name = rt::guard(&raw mut debug_name);
    let file_prefix: *const i8 = (*v8_flags.p()).trace_turbo_file_prefix.value();
    let mut optimization_id: i32 =
        if OptimizedCompilationInfo::IsOptimizing(info) { OptimizedCompilationInfo::optimization_id(info) } else { 0 };
    if rt::strlen(debug_name.get()) > 0 {
        if strcmp(debug_name.get(), c"WasmJSFastApiCall".as_ptr()) == 0 {
            // Don't clobber one wrapper's output with another's.
            *GetVisualizerLogFileName_fast_call_wrappers_count.p() =
                (*GetVisualizerLogFileName_fast_call_wrappers_count.p()).wrapping_add(1);
            optimization_id = *GetVisualizerLogFileName_fast_call_wrappers_count.p();
        }
        SNPrintF(
            span_i8::new_i8_256(&raw mut filename),
            c"%s-%s-%i".as_ptr(),
            rt::va!(file_prefix, debug_name.get(), optimization_id),
        );
    } else if OptimizedCompilationInfo::has_shared_info(info) {
        SNPrintF(
            span_i8::new_i8_256(&raw mut filename),
            c"%s-%p-%i".as_ptr(),
            rt::va!(
                file_prefix,
                HeapObject::address(
                    OptimizedCompilationInfo::shared_info(info).op_arrow().op_arrow() as *const HeapObject
                ) as *mut rt::c_void,
                optimization_id
            ),
        );
    } else {
        SNPrintF(span_i8::new_i8_256(&raw mut filename), c"%s-none-%i".as_ptr(), rt::va!(file_prefix, optimization_id));
    }
    let mut source_file = array_i8_256 { __elems_: [0; 256] };
    let mut source_available: bool = false;
    if (*v8_flags.p()).trace_file_names.to_bool()
        && OptimizedCompilationInfo::has_shared_info(info)
        && IsScript_Tagged_HeapObject(SharedFunctionInfo::script(
            OptimizedCompilationInfo::shared_info(info).op_arrow().op_arrow(),
        ))
    {
        let source_name = Script::name(
            Cast_Script_HeapObject_Tagged(
                SharedFunctionInfo::script(OptimizedCompilationInfo::shared_info(info).op_arrow().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
        );
        if IsString(source_name) {
            let str_ = Cast_String__Object_Tagged(source_name, SourceLocation::CurrentIfDebug());
            if String_::length(str_.op_arrow()) > 0 {
                SNPrintF(
                    span_i8::new_i8_256(&raw mut source_file),
                    c"%s".as_ptr(),
                    rt::va!(rt::scoped(String_::ToCString(str_.op_arrow(), std::ptr::null_mut::<usize>())).0.get()),
                );
                replace___wrap_iter_i8_ptr_i8(
                    array_i8_256::begin(&raw mut source_file),
                    array_i8_256::begin(&raw mut source_file)
                        .__Cr_op_add_isize_const_25494(array_i8_256::size(&raw const source_file) as isize),
                    &(b'/' as i8),
                    &(b'_' as i8),
                );
                source_available = true;
            }
        }
    }
    replace___wrap_iter_i8_ptr_i8(
        array_i8_256::begin(&raw mut filename),
        array_i8_256::begin(&raw mut filename)
            .__Cr_op_add_isize_const_25494(array_i8_256::size(&raw const filename) as isize),
        &(b'/' as i8),
        &(b'_' as i8),
    );
    replace___wrap_iter_i8_ptr_i8(
        array_i8_256::begin(&raw mut filename),
        array_i8_256::begin(&raw mut filename)
            .__Cr_op_add_isize_const_25494(array_i8_256::size(&raw const filename) as isize),
        &(b' ' as i8),
        &(b'_' as i8),
    );
    replace___wrap_iter_i8_ptr_i8(
        array_i8_256::begin(&raw mut filename),
        array_i8_256::begin(&raw mut filename)
            .__Cr_op_add_isize_const_25494(array_i8_256::size(&raw const filename) as isize),
        &(b':' as i8),
        &(b'-' as i8),
    );
    rt::large!(base_dir, array_i8_256);
    if !optional_base_dir.is_null() {
        SNPrintF(
            span_i8::new_i8_256(base_dir),
            c"%s%c".as_ptr(),
            rt::va!(optional_base_dir, OS::DirectorySeparator() as i32),
        );
    } else {
        *array_i8_256::op_index(base_dir, 0) = 0;
    }
    rt::large!(full_filename, array_i8_256);
    if phase.is_null() && !source_available {
        SNPrintF(
            span_i8::new_i8_256(full_filename),
            c"%s%s.%s".as_ptr(),
            rt::va!(array_i8_256::data(base_dir), array_i8_256::data(&raw mut filename), suffix),
        );
    } else if !phase.is_null() && !source_available {
        SNPrintF(
            span_i8::new_i8_256(full_filename),
            c"%s%s-%s.%s".as_ptr(),
            rt::va!(array_i8_256::data(base_dir), array_i8_256::data(&raw mut filename), phase, suffix),
        );
    } else if phase.is_null() && source_available {
        SNPrintF(
            span_i8::new_i8_256(full_filename),
            c"%s%s_%s.%s".as_ptr(),
            rt::va!(
                array_i8_256::data(base_dir),
                array_i8_256::data(&raw mut filename),
                array_i8_256::data(&raw mut source_file),
                suffix
            ),
        );
    } else {
        SNPrintF(
            span_i8::new_i8_256(full_filename),
            c"%s%s_%s-%s.%s".as_ptr(),
            rt::va!(
                array_i8_256::data(base_dir),
                array_i8_256::data(&raw mut filename),
                array_i8_256::data(&raw mut source_file),
                phase,
                suffix
            ),
        );
    }
    let buffer = rt::operator_new(size_of::<[i8; 257]>()) as *mut i8;
    rt::memcpy_inline(
        buffer as *mut rt::c_void,
        array_i8_256::data(full_filename) as *const rt::c_void,
        array_i8_256::size(full_filename),
    );
    *buffer.add(array_i8_256::size(full_filename)) = 0;
    unique_ptr_i8_array::new_i8_ptr_496f(buffer)
}

// Don't clobber one wrapper's output with another's.
pub static GetVisualizerLogFileName_fast_call_wrappers_count: rt::Global<i32> = rt::Global::new(0);

pub unsafe fn SafeId(node: *mut Node) -> i32 { (if node.is_null() { u32::MAX } else { Node::id(node) }) as i32 }

pub unsafe fn SafeMnemonic(node: *mut Node) -> *const i8 {
    if node.is_null() { c"null".as_ptr() } else { Operator::mnemonic(Node::op(node)) }
}

impl JSONGraphWriter {
    pub unsafe fn ctor(
        this: *mut Self,
        os: *mut ostream,
        graph: *const TFGraph,
        positions: *const SourcePositionTable,
        origins: *const NodeOriginTable,
    ) {
        (*this).vptr = &raw const JSONGraphWriter_VTABLE.0.0.slots as *const rt::Table;
        (*this).os_ = os;
        (*this).zone_ = std::ptr::null_mut::<Zone>();
        (*this).graph_ = graph;
        (*this).positions_ = positions;
        (*this).origins_ = origins;
        (*this).first_node_ = true;
        (*this).first_edge_ = true;
    }

    pub unsafe fn PrintPhase(this: *mut Self, phase_name: *const i8) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr((*this).os_, c"{\"name\":\"".as_ptr()),
                phase_name,
            ),
            c"\",\"type\":\"graph\",\"data\":".as_ptr(),
        );
        Self::Print(this);
        op_shl_char_traits_i8_i8_ptr((*this).os_, c"},\n".as_ptr());
    }

    pub unsafe fn Print(this: *mut Self) {
        let mut allocator = rt::room!(AccountingAllocator);
        AccountingAllocator::ctor(&raw mut allocator);
        let _allocator = rt::guard(&raw mut allocator);
        let mut tmp_zone = rt::room!(Zone);
        Zone::ctor(&raw mut tmp_zone, &raw mut allocator, c"Print".as_ptr());
        let _tmp_zone = rt::guard(&raw mut tmp_zone);
        (*this).zone_ = &raw mut tmp_zone;
        let mut all = rt::room!(AllNodes);
        AllNodes::ctor(&raw mut all, (*this).zone_, (*this).graph_, false);
        let mut live = rt::room!(AllNodes);
        AllNodes::ctor(&raw mut live, (*this).zone_, (*this).graph_, true);
        op_shl_char_traits_i8_i8_ptr((*this).os_, c"{\n\"nodes\":[".as_ptr());
        for node in rt::values(
            internal_ZoneVector_Node_ptr_45226::begin(&raw mut all.reachable),
            internal_ZoneVector_Node_ptr_45226::end(&raw mut all.reachable),
        ) {
            Self::PrintNode(this, node, AllNodes::IsLive(&raw const live, node));
        }
        op_shl_char_traits_i8_i8_ptr((*this).os_, c"\n".as_ptr());
        op_shl_char_traits_i8_i8_ptr((*this).os_, c"],\n\"edges\":[".as_ptr());
        for node in rt::values(
            internal_ZoneVector_Node_ptr_45226::begin(&raw mut all.reachable),
            internal_ZoneVector_Node_ptr_45226::end(&raw mut all.reachable),
        ) {
            Self::PrintEdges(this, node);
        }
        op_shl_char_traits_i8_i8_ptr((*this).os_, c"\n".as_ptr());
        op_shl_char_traits_i8_i8_ptr((*this).os_, c"]}".as_ptr());
        (*this).zone_ = std::ptr::null_mut::<Zone>();
    }

    pub unsafe fn PrintNode(this: *mut Self, node: *mut Node, is_live: bool) {
        if (*this).first_node_ {
            (*this).first_node_ = false;
        } else {
            op_shl_char_traits_i8_i8_ptr((*this).os_, c",\n".as_ptr());
        }
        rt::large!(label, ostringstream);
        ostringstream::ctor(label);
        let _label = rt::guard(label);
        rt::large!(title, ostringstream);
        ostringstream::ctor(title);
        let _title = rt::guard(title);
        rt::large!(properties, ostringstream);
        ostringstream::ctor(properties);
        let _properties = rt::guard(properties);
        Operator::PrintTo(Node::op(node), label as *mut ostream, operator_print_verbosity::kSilent);
        Operator::PrintTo(Node::op(node), title as *mut ostream, operator_print_verbosity::kVerbose);
        Operator::PrintPropsTo(Node::op(node), properties as *mut ostream);
        {
            rt::temp!(t_1, JSONEscaped);
            rt::temp!(t_2, JSONEscaped);
            rt::temp!(t_3, JSONEscaped);
            op_shl_char_traits_i8_i8_ptr(
                crate::src::base::string_format::op_shl(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_char_traits_i8_i8_ptr(
                                    crate::src::base::string_format::op_shl(
                                        op_shl_char_traits_i8_i8_ptr(
                                            op_shl_char_traits_i8_i8_ptr(
                                                crate::src::base::string_format::op_shl(
                                                    op_shl_char_traits_i8_i8_ptr(
                                                        ostream::op_shl_i32(
                                                            op_shl_char_traits_i8_i8_ptr(
                                                                (*this).os_,
                                                                c"{\"id\":".as_ptr(),
                                                            ),
                                                            SafeId(node),
                                                        ),
                                                        c",\"label\":\"".as_ptr(),
                                                    ),
                                                    {
                                                        JSONEscaped::ctor_ostringstream_ref(t_1.p(), label);
                                                        t_1.live()
                                                    },
                                                ),
                                                c"\"".as_ptr(),
                                            ),
                                            c",\"title\":\"".as_ptr(),
                                        ),
                                        {
                                            JSONEscaped::ctor_ostringstream_ref(t_2.p(), title);
                                            t_2.live()
                                        },
                                    ),
                                    c"\"".as_ptr(),
                                ),
                                c",\"live\": ".as_ptr(),
                            ),
                            if is_live { c"true".as_ptr() } else { c"false".as_ptr() },
                        ),
                        c",\"properties\":\"".as_ptr(),
                    ),
                    {
                        JSONEscaped::ctor_ostringstream_ref(t_3.p(), properties);
                        t_3.live()
                    },
                ),
                c"\"".as_ptr(),
            )
        };
        let opcode = Node::opcode(node);
        if IrOpcode::IsPhiOpcode(opcode) {
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_i32(
                    op_shl_char_traits_i8_i8_ptr((*this).os_, c",\"rankInputs\":[0,".as_ptr()),
                    NodeProperties::FirstControlIndex(node),
                ),
                c"]".as_ptr(),
            );
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_i32(
                    op_shl_char_traits_i8_i8_ptr((*this).os_, c",\"rankWithInput\":[".as_ptr()),
                    NodeProperties::FirstControlIndex(node),
                ),
                c"]".as_ptr(),
            );
        } else if opcode as i32 == IrOpcode::kIfTrue as i32
            || opcode as i32 == IrOpcode::kIfFalse as i32
            || opcode as i32 == IrOpcode::kLoop as i32
        {
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_i32(
                    op_shl_char_traits_i8_i8_ptr((*this).os_, c",\"rankInputs\":[".as_ptr()),
                    NodeProperties::FirstControlIndex(node),
                ),
                c"]".as_ptr(),
            );
        }
        if opcode as i32 == IrOpcode::kBranch as i32 {
            op_shl_char_traits_i8_i8_ptr((*this).os_, c",\"rankInputs\":[0]".as_ptr());
        }
        if !(*this).positions_.is_null() {
            let position = SourcePositionTable::GetSourcePosition_Node_ptr((*this).positions_, node);
            if position.IsKnown() {
                op_shl_SourcePositionAsJSON_ref(
                    op_shl_char_traits_i8_i8_ptr((*this).os_, c", \"sourcePosition\" : ".as_ptr()),
                    &AsJSON_SourcePosition_ref(&raw const position),
                );
            }
        }
        if !(*this).origins_.is_null() {
            let mut origin = NodeOriginTable::GetNodeOrigin_Node_ptr((*this).origins_, node);
            if NodeOrigin::IsKnown(&raw mut origin) {
                op_shl_NodeOriginAsJSON_ref(
                    op_shl_char_traits_i8_i8_ptr((*this).os_, c", \"origin\" : ".as_ptr()),
                    &AsJSON(&raw const origin),
                );
            }
        }
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr((*this).os_, c",\"opcode\":\"".as_ptr()),
                IrOpcode::Mnemonic(Node::opcode(node)),
            ),
            c"\"".as_ptr(),
        );
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr((*this).os_, c",\"control\":".as_ptr()),
            if NodeProperties::IsControl(node) { c"true".as_ptr() } else { c"false".as_ptr() },
        );
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_i32(
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_i32(
                        op_shl_char_traits_i8_i8_ptr(
                            ostream::op_shl_i32(
                                op_shl_char_traits_i8_i8_ptr(
                                    ostream::op_shl_i32(
                                        op_shl_char_traits_i8_i8_ptr(
                                            ostream::op_shl_i32(
                                                op_shl_char_traits_i8_i8_ptr(
                                                    ostream::op_shl_i32(
                                                        op_shl_char_traits_i8_i8_ptr(
                                                            (*this).os_,
                                                            c",\"opinfo\":\"".as_ptr(),
                                                        ),
                                                        Operator::ValueInputCount(Node::op(node)),
                                                    ),
                                                    c" v ".as_ptr(),
                                                ),
                                                Operator::EffectInputCount(Node::op(node)),
                                            ),
                                            c" eff ".as_ptr(),
                                        ),
                                        Operator::ControlInputCount(Node::op(node)),
                                    ),
                                    c" ctrl in, ".as_ptr(),
                                ),
                                Operator::ValueOutputCount(Node::op(node)),
                            ),
                            c" v ".as_ptr(),
                        ),
                        Operator::EffectOutputCount(Node::op(node)),
                    ),
                    c" eff ".as_ptr(),
                ),
                Operator::ControlOutputCount(Node::op(node)),
            ),
            c" ctrl out\"".as_ptr(),
        );
        let mut type_opt: __Cr_optional_Type_d4014 =
            ((**(this as *const *const JSONGraphWriter_vtable)).GetType)(this, node);
        if type_opt.to_bool() {
            rt::large!(type_out, ostringstream);
            ostringstream::ctor(type_out);
            let _type_out = rt::guard(type_out);
            Type::PrintTo(__Cr_optional_Type_d4014::op_arrow(&raw mut type_opt), type_out as *mut ostream);
            {
                rt::temp!(t_4, JSONEscaped);
                op_shl_char_traits_i8_i8_ptr(
                    crate::src::base::string_format::op_shl(
                        op_shl_char_traits_i8_i8_ptr((*this).os_, c",\"type\":\"".as_ptr()),
                        {
                            JSONEscaped::ctor_ostringstream_ref(t_4.p(), type_out);
                            t_4.live()
                        },
                    ),
                    c"\"".as_ptr(),
                )
            };
        }
        op_shl_char_traits_i8_i8_ptr((*this).os_, c"}".as_ptr());
    }

    pub unsafe fn PrintEdges(this: *mut Self, node: *mut Node) {
        let mut i: i32 = 0;
        while i < Node::InputCount(node) {
            'next: {
                let input = Node::InputAt(node, i);
                if input.is_null() {
                    break 'next;
                }
                Self::PrintEdge(this, node, i, input);
            }
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn PrintEdge(this: *mut Self, from: *mut Node, index: i32, to: *mut Node) {
        if (*this).first_edge_ {
            (*this).first_edge_ = false;
        } else {
            op_shl_char_traits_i8_i8_ptr((*this).os_, c",\n".as_ptr());
        }
        let mut edge_type: *const i8 = std::ptr::null::<i8>();
        if index < NodeProperties::FirstValueIndex(from) {
            edge_type = c"unknown".as_ptr();
        } else if index < NodeProperties::FirstContextIndex(from) {
            edge_type = c"value".as_ptr();
        } else if index < NodeProperties::FirstFrameStateIndex(from) {
            edge_type = c"context".as_ptr();
        } else if index < NodeProperties::FirstEffectIndex(from) {
            edge_type = c"frame-state".as_ptr();
        } else if index < NodeProperties::FirstControlIndex(from) {
            edge_type = c"effect".as_ptr();
        } else {
            edge_type = c"control".as_ptr();
        }
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_i32(
                        op_shl_char_traits_i8_i8_ptr(
                            ostream::op_shl_i32(
                                op_shl_char_traits_i8_i8_ptr(
                                    ostream::op_shl_i32(
                                        op_shl_char_traits_i8_i8_ptr((*this).os_, c"{\"source\":".as_ptr()),
                                        SafeId(to),
                                    ),
                                    c",\"target\":".as_ptr(),
                                ),
                                SafeId(from),
                            ),
                            c",\"index\":".as_ptr(),
                        ),
                        index,
                    ),
                    c",\"type\":\"".as_ptr(),
                ),
                edge_type,
            ),
            c"\"}".as_ptr(),
        );
    }

    pub unsafe fn GetType(this: *mut Self, node: *mut Node) -> __Cr_optional_Type_d4014 {
        if !NodeProperties::IsTyped(node) {
            return __Cr_optional_Type_d4014::new_nullopt_t(nullopt);
        }
        __Cr_optional_Type_d4014::new_Type_0(NodeProperties::GetType(node))
    }
}

pub unsafe fn op_shl_GraphAsJSON_ref(os: *mut ostream, ad: *const GraphAsJSON) -> *mut ostream {
    let mut writer = rt::room!(JSONGraphWriter);
    JSONGraphWriter::ctor(&raw mut writer, os, (*ad).graph, (*ad).positions, (*ad).origins);
    JSONGraphWriter::Print(&raw mut writer);
    os
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphC1Visualizer {
    pub os_: *mut ostream,
    pub indent_: i32,
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphC1Visualizer_Tag {
    pub visualizer_: *mut GraphC1Visualizer,
    pub name_: *const i8,
}

impl rt::Destroy for GraphC1Visualizer_Tag {
    #[inline(always)]
    unsafe fn destroy(this: *mut GraphC1Visualizer_Tag) { GraphC1Visualizer_Tag::dtor(this) }
}

impl GraphC1Visualizer_Tag {
    #[inline]
    pub unsafe fn new(visualizer: *mut GraphC1Visualizer, name: *const i8) -> Self {
        let this = Self { visualizer_: visualizer, name_: name };
        GraphC1Visualizer::PrintIndent(visualizer);
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr((*this.visualizer_).os_, c"begin_".as_ptr()),
                name,
            ),
            c"\n".as_ptr(),
        );
        (*visualizer).indent_ = (*visualizer).indent_.wrapping_add(1);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*(*this).visualizer_).indent_ = (*(*this).visualizer_).indent_.wrapping_sub(1);
        GraphC1Visualizer::PrintIndent((*this).visualizer_);
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr((*(*this).visualizer_).os_, c"end_".as_ptr()),
                (*this).name_,
            ),
            c"\n".as_ptr(),
        );
    }
}

impl GraphC1Visualizer {
    pub unsafe fn PrintIndent(this: *mut Self) {
        let mut i: i32 = 0;
        while i < (*this).indent_ {
            op_shl_char_traits_i8_i8_ptr((*this).os_, c"  ".as_ptr());
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn ctor(this: *mut Self, os: *mut ostream, zone: *mut Zone) {
        (*this).os_ = os;
        (*this).indent_ = 0;
        (*this).zone_ = zone;
    }

    pub unsafe fn PrintStringProperty(this: *mut Self, name: *const i8, value: *const i8) {
        Self::PrintIndent(this);
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr((*this).os_, name), c" \"".as_ptr()),
                value,
            ),
            c"\"\n".as_ptr(),
        );
    }

    pub unsafe fn PrintLongProperty(this: *mut Self, name: *const i8, value: isize) {
        Self::PrintIndent(this);
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_i32(
                op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr((*this).os_, name), c" ".as_ptr()),
                (value / 1000) as i32,
            ),
            c"\n".as_ptr(),
        );
    }

    pub unsafe fn PrintBlockProperty(this: *mut Self, name: *const i8, rpo_number: i32) {
        Self::PrintIndent(this);
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_i32(
                op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr((*this).os_, name), c" \"B".as_ptr()),
                rpo_number,
            ),
            c"\"\n".as_ptr(),
        );
    }

    pub unsafe fn PrintIntProperty(this: *mut Self, name: *const i8, value: i32) {
        Self::PrintIndent(this);
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_i32(
                op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr((*this).os_, name), c" ".as_ptr()),
                value,
            ),
            c"\n".as_ptr(),
        );
    }

    pub unsafe fn PrintCompilation(this: *mut Self, info: *const OptimizedCompilationInfo) {
        let _tag = rt::scoped(GraphC1Visualizer_Tag::new(this, c"compilation".as_ptr()));
        let mut name = OptimizedCompilationInfo::GetDebugName(info);
        let _name = rt::guard(&raw mut name);
        if OptimizedCompilationInfo::IsOptimizing(info) {
            Self::PrintStringProperty(this, c"name".as_ptr(), name.get());
            Self::PrintIndent(this);
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_i32(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_char_traits_i8_i8_ptr((*this).os_, c"method \"".as_ptr()),
                            name.get(),
                        ),
                        c":".as_ptr(),
                    ),
                    OptimizedCompilationInfo::optimization_id(info),
                ),
                c"\"\n".as_ptr(),
            );
        } else {
            Self::PrintStringProperty(this, c"name".as_ptr(), name.get());
            Self::PrintStringProperty(this, c"method".as_ptr(), c"stub".as_ptr());
        }
        Self::PrintLongProperty(this, c"date".as_ptr(), {
            let this_1 = V8::GetCurrentPlatform();
            Platform::CurrentClockTimeMilliseconds(this_1)
        });
    }

    pub unsafe fn PrintNodeId(this: *mut Self, n: *mut Node) {
        ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr((*this).os_, c"n".as_ptr()), SafeId(n));
    }

    pub unsafe fn PrintNode(this: *mut Self, n: *mut Node) {
        Self::PrintNodeId(this, n);
        op_shl_char_traits_i8_i8_ptr(
            crate::src::compiler::operator::op_shl(
                op_shl_char_traits_i8_i8_ptr((*this).os_, c" ".as_ptr()),
                Node::op(n),
            ),
            c" ".as_ptr(),
        );
        Self::PrintInputs(this, n);
    }

    pub unsafe fn PrintInputs_const_iterator(
        this: *mut Self,
        i: *mut Node_Inputs_const_iterator,
        mut count: i32,
        prefix: *const i8,
    ) {
        if count > 0 {
            op_shl_char_traits_i8_i8_ptr((*this).os_, prefix);
        }
        while count > 0 {
            op_shl_char_traits_i8_i8_ptr((*this).os_, c" ".as_ptr());
            Self::PrintNodeId(this, (*i).op_deref());
            Node_Inputs_const_iterator::op_inc(i);
            count = count.wrapping_sub(1);
        }
    }

    pub unsafe fn PrintInputs(this: *mut Self, node: *mut Node) {
        let mut i: Node_Inputs_const_iterator = Node::inputs(node).begin();
        Self::PrintInputs_const_iterator(this, &raw mut i, Operator::ValueInputCount(Node::op(node)), c" ".as_ptr());
        Self::PrintInputs_const_iterator(
            this,
            &raw mut i,
            OperatorProperties::GetContextInputCount(Node::op(node)),
            c" Ctx:".as_ptr(),
        );
        Self::PrintInputs_const_iterator(
            this,
            &raw mut i,
            OperatorProperties::GetFrameStateInputCount(Node::op(node)),
            c" FS:".as_ptr(),
        );
        Self::PrintInputs_const_iterator(
            this,
            &raw mut i,
            Operator::EffectInputCount(Node::op(node)),
            c" Eff:".as_ptr(),
        );
        Self::PrintInputs_const_iterator(
            this,
            &raw mut i,
            Operator::ControlInputCount(Node::op(node)),
            c" Ctrl:".as_ptr(),
        );
    }

    pub unsafe fn PrintType(this: *mut Self, node: *mut Node) {
        if NodeProperties::IsTyped(node) {
            let type_ = NodeProperties::GetType(node);
            crate::src::compiler::turbofan_types::op_shl(
                op_shl_char_traits_i8_i8_ptr((*this).os_, c" type:".as_ptr()),
                type_,
            );
        }
    }

    pub unsafe fn PrintSchedule(
        this: *mut Self,
        phase: *const i8,
        schedule: *const Schedule,
        positions: *const SourcePositionTable,
        instructions: *const InstructionSequence,
    ) {
        let _tag = rt::scoped(GraphC1Visualizer_Tag::new(this, c"cfg".as_ptr()));
        Self::PrintStringProperty(this, c"name".as_ptr(), phase);
        let rpo = Schedule::rpo_order_const(schedule);
        let mut i: usize = 0;
        while i < internal_ZoneVector_BasicBlock_ptr_6b328::size(rpo) {
            {
                let current = *internal_ZoneVector_BasicBlock_ptr_6b328::op_index_const(rpo, i);
                let _block_tag = rt::scoped(GraphC1Visualizer_Tag::new(this, c"block".as_ptr()));
                Self::PrintBlockProperty(this, c"name".as_ptr(), BasicBlock::rpo_number(current));
                Self::PrintIntProperty(this, c"from_bci".as_ptr(), -1);
                Self::PrintIntProperty(this, c"to_bci".as_ptr(), -1);
                Self::PrintIndent(this);
                op_shl_char_traits_i8_i8_ptr((*this).os_, c"predecessors".as_ptr());
                let range_1: *mut internal_ZoneVector_BasicBlock_ptr_6b328 = BasicBlock::predecessors(current);
                for predecessor in rt::values(
                    internal_ZoneVector_BasicBlock_ptr_6b328::begin(range_1),
                    internal_ZoneVector_BasicBlock_ptr_6b328::end(range_1),
                ) {
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_i32(
                            op_shl_char_traits_i8_i8_ptr((*this).os_, c" \"B".as_ptr()),
                            BasicBlock::rpo_number(predecessor),
                        ),
                        c"\"".as_ptr(),
                    );
                }
                op_shl_char_traits_i8_i8_ptr((*this).os_, c"\n".as_ptr());
                Self::PrintIndent(this);
                op_shl_char_traits_i8_i8_ptr((*this).os_, c"successors".as_ptr());
                let range_2: *mut internal_ZoneVector_BasicBlock_ptr_6b328 = BasicBlock::successors(current);
                for successor in rt::values(
                    internal_ZoneVector_BasicBlock_ptr_6b328::begin(range_2),
                    internal_ZoneVector_BasicBlock_ptr_6b328::end(range_2),
                ) {
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_i32(
                            op_shl_char_traits_i8_i8_ptr((*this).os_, c" \"B".as_ptr()),
                            BasicBlock::rpo_number(successor),
                        ),
                        c"\"".as_ptr(),
                    );
                }
                op_shl_char_traits_i8_i8_ptr((*this).os_, c"\n".as_ptr());
                Self::PrintIndent(this);
                op_shl_char_traits_i8_i8_ptr((*this).os_, c"xhandlers\n".as_ptr());
                Self::PrintIndent(this);
                op_shl_char_traits_i8_i8_ptr((*this).os_, c"flags\n".as_ptr());
                if !BasicBlock::dominator(current).is_null() {
                    Self::PrintBlockProperty(
                        this,
                        c"dominator".as_ptr(),
                        BasicBlock::rpo_number(BasicBlock::dominator(current)),
                    );
                }
                Self::PrintIntProperty(this, c"loop_depth".as_ptr(), BasicBlock::loop_depth(current));
                let instruction_block = InstructionSequence::InstructionBlockAt_const(
                    instructions,
                    RpoNumber::FromInt(BasicBlock::rpo_number(current)),
                );
                if InstructionBlock::code_start(instruction_block) >= 0 {
                    let first_index = InstructionBlock::first_instruction_index(instruction_block);
                    let last_index = InstructionBlock::last_instruction_index(instruction_block);
                    Self::PrintIntProperty(
                        this,
                        c"first_lir_id".as_ptr(),
                        LifetimePosition::GapFromInstructionIndex(first_index).value(),
                    );
                    Self::PrintIntProperty(
                        this,
                        c"last_lir_id".as_ptr(),
                        LifetimePosition::InstructionFromInstructionIndex(last_index).value(),
                    );
                }
                {
                    let _states_tag = rt::scoped(GraphC1Visualizer_Tag::new(this, c"states".as_ptr()));
                    let _locals_tag = rt::scoped(GraphC1Visualizer_Tag::new(this, c"locals".as_ptr()));
                    let mut total: i32 = 0;
                    let mut it = BasicBlock::begin(current) as *const *mut Node;
                    while it != BasicBlock::end(current) as *const *mut Node {
                        if Node::opcode(*it) as i32 == IrOpcode::kPhi as i32 {
                            total = total.wrapping_add(1);
                        }
                        it = it.add(1);
                    }
                    Self::PrintIntProperty(this, c"size".as_ptr(), total);
                    Self::PrintStringProperty(this, c"method".as_ptr(), c"None".as_ptr());
                    let mut index: i32 = 0;
                    let mut it = BasicBlock::begin(current) as *const *mut Node;
                    while it != BasicBlock::end(current) as *const *mut Node {
                        'next: {
                            if Node::opcode(*it) as i32 != IrOpcode::kPhi as i32 {
                                break 'next;
                            }
                            Self::PrintIndent(this);
                            op_shl_char_traits_i8_i8_ptr(ostream::op_shl_i32((*this).os_, index), c" ".as_ptr());
                            Self::PrintNodeId(this, *it);
                            op_shl_char_traits_i8_i8_ptr((*this).os_, c" [".as_ptr());
                            Self::PrintInputs(this, *it);
                            op_shl_char_traits_i8_i8_ptr((*this).os_, c"]\n".as_ptr());
                            index = index.wrapping_add(1);
                        }
                        it = it.add(1);
                    }
                }
                {
                    let _HIR_tag = rt::scoped(GraphC1Visualizer_Tag::new(this, c"HIR".as_ptr()));
                    let mut it = BasicBlock::begin(current) as *const *mut Node;
                    while it != BasicBlock::end(current) as *const *mut Node {
                        'next: {
                            let node = *it;
                            if Node::opcode(node) as i32 == IrOpcode::kPhi as i32 {
                                break 'next;
                            }
                            let uses = Node::UseCount(node);
                            Self::PrintIndent(this);
                            op_shl_char_traits_i8_i8_ptr(
                                ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr((*this).os_, c"0 ".as_ptr()), uses),
                                c" ".as_ptr(),
                            );
                            Self::PrintNode(this, node);
                            if (*v8_flags.p()).trace_turbo_types.to_bool() {
                                op_shl_char_traits_i8_i8_ptr((*this).os_, c" ".as_ptr());
                                Self::PrintType(this, node);
                            }
                            if !positions.is_null() {
                                let position = SourcePositionTable::GetSourcePosition_Node_ptr(positions, node);
                                if position.IsKnown() {
                                    op_shl_char_traits_i8_i8_ptr((*this).os_, c" pos:".as_ptr());
                                    if position.isInlined() {
                                        op_shl_char_traits_i8_i8_ptr(
                                            ostream::op_shl_i32(
                                                op_shl_char_traits_i8_i8_ptr((*this).os_, c"inlining(".as_ptr()),
                                                position.InliningId(),
                                            ),
                                            c"),".as_ptr(),
                                        );
                                    }
                                    ostream::op_shl_i32((*this).os_, position.ScriptOffset());
                                }
                            }
                            op_shl_char_traits_i8_i8_ptr((*this).os_, c" <|@\n".as_ptr());
                        }
                        it = it.add(1);
                    }
                    let control = BasicBlock::control(current);
                    if control as i32 != BasicBlock::kNone as i32 {
                        Self::PrintIndent(this);
                        op_shl_char_traits_i8_i8_ptr((*this).os_, c"0 0 ".as_ptr());
                        if !BasicBlock::control_input(current).is_null() {
                            Self::PrintNode(this, BasicBlock::control_input(current));
                        } else {
                            op_shl_char_traits_i8_i8_ptr(
                                ostream::op_shl_i32((*this).os_, (-1i32).wrapping_sub(BasicBlock::rpo_number(current))),
                                c" Goto".as_ptr(),
                            );
                        }
                        op_shl_char_traits_i8_i8_ptr((*this).os_, c" ->".as_ptr());
                        let range_3: *mut internal_ZoneVector_BasicBlock_ptr_6b328 = BasicBlock::successors(current);
                        for successor in rt::values(
                            internal_ZoneVector_BasicBlock_ptr_6b328::begin(range_3),
                            internal_ZoneVector_BasicBlock_ptr_6b328::end(range_3),
                        ) {
                            ostream::op_shl_i32(
                                op_shl_char_traits_i8_i8_ptr((*this).os_, c" B".as_ptr()),
                                BasicBlock::rpo_number(successor),
                            );
                        }
                        if (*v8_flags.p()).trace_turbo_types.to_bool() && !BasicBlock::control_input(current).is_null()
                        {
                            op_shl_char_traits_i8_i8_ptr((*this).os_, c" ".as_ptr());
                            Self::PrintType(this, BasicBlock::control_input(current));
                        }
                        op_shl_char_traits_i8_i8_ptr((*this).os_, c" <|@\n".as_ptr());
                    }
                }
                if !instructions.is_null() {
                    let _LIR_tag = rt::scoped(GraphC1Visualizer_Tag::new(this, c"LIR".as_ptr()));
                    let mut j = InstructionBlock::first_instruction_index(instruction_block);
                    while j <= InstructionBlock::last_instruction_index(instruction_block) {
                        Self::PrintIndent(this);
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_Instruction_ref(
                                op_shl_char_traits_i8_i8_ptr(ostream::op_shl_i32((*this).os_, j), c" ".as_ptr()),
                                InstructionSequence::InstructionAt(instructions, j),
                            ),
                            c" <|@\n".as_ptr(),
                        );
                        j = j.wrapping_add(1);
                    }
                }
            }
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn PrintLiveRanges(this: *mut Self, phase: *const i8, data: *const RegisterAllocationData) {
        let _tag = rt::scoped(GraphC1Visualizer_Tag::new(this, c"intervals".as_ptr()));
        Self::PrintStringProperty(this, c"name".as_ptr(), phase);
        let range_1: *const ZoneVector_TopLevelLiveRange_ptr =
            RegisterAllocationData::fixed_double_live_ranges_const(data);
        for at_1 in rt::each(
            ZoneVector_TopLevelLiveRange_ptr::begin_const(range_1),
            ZoneVector_TopLevelLiveRange_ptr::end_const(range_1),
        ) {
            let range = *at_1 as *const TopLevelLiveRange;
            Self::PrintLiveRangeChain(this, range, c"fixed".as_ptr());
        }
        let range_2: *const ZoneVector_TopLevelLiveRange_ptr = RegisterAllocationData::fixed_live_ranges_const(data);
        for at_2 in rt::each(
            ZoneVector_TopLevelLiveRange_ptr::begin_const(range_2),
            ZoneVector_TopLevelLiveRange_ptr::end_const(range_2),
        ) {
            let range = *at_2 as *const TopLevelLiveRange;
            Self::PrintLiveRangeChain(this, range, c"fixed".as_ptr());
        }
        let range_3: *const ZoneVector_TopLevelLiveRange_ptr = RegisterAllocationData::live_ranges_const(data);
        for at_3 in rt::each(
            ZoneVector_TopLevelLiveRange_ptr::begin_const(range_3),
            ZoneVector_TopLevelLiveRange_ptr::end_const(range_3),
        ) {
            let range = *at_3 as *const TopLevelLiveRange;
            Self::PrintLiveRangeChain(this, range, c"object".as_ptr());
        }
    }

    pub unsafe fn PrintLiveRangeChain(this: *mut Self, range: *const TopLevelLiveRange, type_: *const i8) {
        if range.is_null() || LiveRange::IsEmpty(range as *const LiveRange) {
            return;
        }
        let vreg = TopLevelLiveRange::vreg(range);
        let mut child = range as *const LiveRange;
        while !child.is_null() {
            Self::PrintLiveRange(this, child, type_, vreg);
            child = LiveRange::next(child);
        }
    }

    pub unsafe fn PrintLiveRange(this: *mut Self, range: *const LiveRange, type_: *const i8, vreg: i32) {
        if !range.is_null() && !LiveRange::IsEmpty(range) {
            Self::PrintIndent(this);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_i32(
                        op_shl_char_traits_i8_i8_ptr(ostream::op_shl_i32((*this).os_, vreg), c":".as_ptr()),
                        LiveRange::relative_id(range),
                    ),
                    c" ".as_ptr(),
                ),
                type_,
            );
            if LiveRange::HasRegisterAssigned(range) {
                let op = AllocatedOperand::cast_InstructionOperand_ref(&LiveRange::GetAssignedOperand(range));
                if InstructionOperand::IsRegister(&raw const op.base.base) {
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_Register_const_i8_ptr(
                            op_shl_char_traits_i8_i8_ptr((*this).os_, c" \"".as_ptr()),
                            RegisterBase_Register_16::from_code(op.base.register_code() as i8),
                        ),
                        c"\"".as_ptr(),
                    );
                } else if InstructionOperand::IsDoubleRegister(&raw const op.base.base) {
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_XMMRegister_const_i8_ptr(
                            op_shl_char_traits_i8_i8_ptr((*this).os_, c" \"".as_ptr()),
                            RegisterBase_XMMRegister_16::from_code(op.base.register_code() as i8),
                        ),
                        c"\"".as_ptr(),
                    );
                } else if InstructionOperand::IsFloatRegister(&raw const op.base.base) {
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_XMMRegister_const_i8_ptr(
                            op_shl_char_traits_i8_i8_ptr((*this).os_, c" \"".as_ptr()),
                            RegisterBase_XMMRegister_16::from_code(op.base.register_code() as i8),
                        ),
                        c"\"".as_ptr(),
                    );
                } else if InstructionOperand::IsSimd256Register(&raw const op.base.base) {
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_YMMRegister_const_i8_ptr(
                            op_shl_char_traits_i8_i8_ptr((*this).os_, c" \"".as_ptr()),
                            YMMRegister::from_code(op.base.register_code()),
                        ),
                        c"\"".as_ptr(),
                    );
                } else {
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_XMMRegister_const_i8_ptr(
                            op_shl_char_traits_i8_i8_ptr((*this).os_, c" \"".as_ptr()),
                            RegisterBase_XMMRegister_16::from_code(op.base.register_code() as i8),
                        ),
                        c"\"".as_ptr(),
                    );
                }
            } else if LiveRange::spilled(range) {
                let top = LiveRange::TopLevel_const(range);
                let mut index: i32 = -1;
                if TopLevelLiveRange::HasSpillRange(top) {
                    index = kMaxInt;
                } else if (*TopLevelLiveRange::GetSpillOperand(top)).IsConstant() {
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_i32(
                            op_shl_char_traits_i8_i8_ptr((*this).os_, c" \"const(nostack):".as_ptr()),
                            (*ConstantOperand::compiler_cast_InstructionOperand_ptr_50454(
                                TopLevelLiveRange::GetSpillOperand(top),
                            ))
                            .virtual_register(),
                        ),
                        c"\"".as_ptr(),
                    );
                } else {
                    index = (*AllocatedOperand::compiler_cast_InstructionOperand_ptr_68857(
                        TopLevelLiveRange::GetSpillOperand(top),
                    ))
                    .base
                    .index();
                    if IsFloatingPoint(LiveRange::representation(top as *const LiveRange)) {
                        op_shl_char_traits_i8_i8_ptr(
                            ostream::op_shl_i32(
                                op_shl_char_traits_i8_i8_ptr((*this).os_, c" \"fp_stack:".as_ptr()),
                                index,
                            ),
                            c"\"".as_ptr(),
                        );
                    } else {
                        op_shl_char_traits_i8_i8_ptr(
                            ostream::op_shl_i32(
                                op_shl_char_traits_i8_i8_ptr((*this).os_, c" \"stack:".as_ptr()),
                                index,
                            ),
                            c"\"".as_ptr(),
                        );
                    }
                }
            }
            let parent = LiveRange::TopLevel_const(range);
            ostream::op_shl_i32(
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_i32(
                        op_shl_char_traits_i8_i8_ptr((*this).os_, c" ".as_ptr()),
                        TopLevelLiveRange::vreg(parent),
                    ),
                    c":".as_ptr(),
                ),
                LiveRange::relative_id(parent as *const LiveRange),
            );
            // TODO(herhut) Find something useful to print for the hint field
            if !TopLevelLiveRange::get_bundle(parent).is_null() {
                ostream::op_shl_i32(
                    op_shl_char_traits_i8_i8_ptr((*this).os_, c" B".as_ptr()),
                    LiveRangeBundle::id(TopLevelLiveRange::get_bundle(parent)),
                );
            } else {
                op_shl_char_traits_i8_i8_ptr((*this).os_, c" unknown".as_ptr());
            }
            let range_1: *const UseIntervalVector = LiveRange::intervals(range);
            for interval in rt::each(UseIntervalVector::begin_const(range_1), UseIntervalVector::end_const(range_1)) {
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_i32(
                        op_shl_char_traits_i8_i8_ptr(
                            ostream::op_shl_i32(
                                op_shl_char_traits_i8_i8_ptr((*this).os_, c" [".as_ptr()),
                                (*interval).start().value(),
                            ),
                            c", ".as_ptr(),
                        ),
                        (*interval).end().value(),
                    ),
                    c"[".as_ptr(),
                );
            }
            let range_2 = LiveRange::positions(range);
            for at_2 in rt::each(range_2.begin(), range_2.end()) {
                let pos = *at_2 as *const UsePosition;
                if UsePosition::RegisterIsBeneficial(pos) || FlagValues::trace_all_uses.to_bool() {
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_i32(
                            op_shl_char_traits_i8_i8_ptr((*this).os_, c" ".as_ptr()),
                            UsePosition::pos(pos).value(),
                        ),
                        c" M".as_ptr(),
                    );
                }
            }
            op_shl_char_traits_i8_i8_ptr((*this).os_, c" \"\"\n".as_ptr());
        }
    }
}

pub unsafe fn op_shl_AsC1VCompilation_ref(os: *mut ostream, ac: *const AsC1VCompilation) -> *mut ostream {
    let mut allocator = rt::room!(AccountingAllocator);
    AccountingAllocator::ctor(&raw mut allocator);
    let _allocator = rt::guard(&raw mut allocator);
    let mut tmp_zone = rt::room!(Zone);
    Zone::ctor(&raw mut tmp_zone, &raw mut allocator, c"operator<<".as_ptr());
    let _tmp_zone = rt::guard(&raw mut tmp_zone);
    {
        let mut t_1 = rt::room!(GraphC1Visualizer);
        GraphC1Visualizer::ctor(&raw mut t_1, os, &raw mut tmp_zone);
        GraphC1Visualizer::PrintCompilation(&raw mut t_1, (*ac).info_);
    }
    os
}

pub unsafe fn op_shl(os: *mut ostream, ac: *const AsC1V) -> *mut ostream {
    let mut allocator = rt::room!(AccountingAllocator);
    AccountingAllocator::ctor(&raw mut allocator);
    let _allocator = rt::guard(&raw mut allocator);
    let mut tmp_zone = rt::room!(Zone);
    Zone::ctor(&raw mut tmp_zone, &raw mut allocator, c"operator<<".as_ptr());
    let _tmp_zone = rt::guard(&raw mut tmp_zone);
    {
        let mut t_1 = rt::room!(GraphC1Visualizer);
        GraphC1Visualizer::ctor(&raw mut t_1, os, &raw mut tmp_zone);
        GraphC1Visualizer::PrintSchedule(
            &raw mut t_1,
            (*ac).phase_,
            (*ac).schedule_,
            (*ac).positions_,
            (*ac).instructions_,
        );
    }
    os
}

pub unsafe fn op_shl_AsC1VRegisterAllocationData_ref(
    os: *mut ostream,
    ac: *const AsC1VRegisterAllocationData,
) -> *mut ostream {
    let mut allocator = rt::room!(AccountingAllocator);
    AccountingAllocator::ctor(&raw mut allocator);
    let _allocator = rt::guard(&raw mut allocator);
    let mut tmp_zone = rt::room!(Zone);
    Zone::ctor(&raw mut tmp_zone, &raw mut allocator, c"operator<<".as_ptr());
    let _tmp_zone = rt::guard(&raw mut tmp_zone);
    {
        let mut t_1 = rt::room!(GraphC1Visualizer);
        GraphC1Visualizer::ctor(&raw mut t_1, os, &raw mut tmp_zone);
        GraphC1Visualizer::PrintLiveRanges(&raw mut t_1, (*ac).phase_, (*ac).data_);
    }
    os
}

pub const kUnvisited: i32 = 0;

pub const kOnStack: i32 = 1;

pub const kVisited: i32 = 2;

pub unsafe fn op_shl_AsRPO_ref(os: *mut ostream, ar: *const AsRPO) -> *mut ostream {
    let mut allocator = rt::room!(AccountingAllocator);
    AccountingAllocator::ctor(&raw mut allocator);
    let _allocator = rt::guard(&raw mut allocator);
    let mut local_zone = rt::room!(Zone);
    Zone::ctor(&raw mut local_zone, &raw mut allocator, c"operator<<".as_ptr());
    let _local_zone = rt::guard(&raw mut local_zone);
    let mut state =
        ZoneVector_u8::new_usize_u8_Zone_ptr(TFGraph::NodeCount((*ar).graph), kUnvisited as u8, &raw mut local_zone);
    let mut stack = ZoneStack_Node_ptr::new(&raw mut local_zone);
    let _stack = rt::guard(&raw mut stack);
    stack_Node_ptr_ZoneDeque_Node_ptr::__Cr_push_Node_ptr_ref_27656(
        &raw mut stack.base,
        &mut TFGraph::end((*ar).graph),
    );
    *ZoneVector_u8::op_index(&raw mut state, Node::id(TFGraph::end((*ar).graph)) as usize) = kOnStack as u8;
    while !stack_Node_ptr_ZoneDeque_Node_ptr::empty(&raw const stack.base) {
        let n = *stack_Node_ptr_ZoneDeque_Node_ptr::top(&raw mut stack.base);
        let mut pop: bool = true;
        let range_1 = Node::inputs(n);
        let mut begin_1: Node_Inputs_const_iterator = range_1.begin();
        let end_1: Node_Inputs_const_iterator = range_1.end();
        while begin_1.op_ne(end_1) {
            let i: *mut Node = begin_1.op_deref();
            if *ZoneVector_u8::op_index(&raw mut state, Node::id(i) as usize) as i32 == kUnvisited {
                *ZoneVector_u8::op_index(&raw mut state, Node::id(i) as usize) = kOnStack as u8;
                stack_Node_ptr_ZoneDeque_Node_ptr::__Cr_push_Node_ptr_ref_366ee(&raw mut stack.base, &raw const i);
                pop = false;
                break;
            }
            Node_Inputs_const_iterator::op_inc(&raw mut begin_1);
        }
        if pop {
            *ZoneVector_u8::op_index(&raw mut state, Node::id(n) as usize) = kVisited as u8;
            stack_Node_ptr_ZoneDeque_Node_ptr::pop(&raw mut stack.base);
            op_shl_char_traits_i8_i8_ptr(
                crate::src::compiler::operator::op_shl(
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_u32(op_shl_char_traits_i8_i8_ptr(os, c"#".as_ptr()), Node::id(n)),
                        c":".as_ptr(),
                    ),
                    Node::op(n),
                ),
                c"(".as_ptr(),
            );
            // Print the inputs.
            let mut j: i32 = 0;
            let range_2 = Node::inputs(n);
            let mut begin_2: Node_Inputs_const_iterator = range_2.begin();
            let end_2: Node_Inputs_const_iterator = range_2.end();
            while begin_2.op_ne(end_2) {
                let i: *mut Node = begin_2.op_deref();
                let is_1 = j > 0;
                j = j.wrapping_add(1);
                if is_1 {
                    op_shl_char_traits_i8_i8_ptr(os, c", ".as_ptr());
                }
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c"#".as_ptr()), SafeId(i)),
                        c":".as_ptr(),
                    ),
                    SafeMnemonic(i),
                );
                Node_Inputs_const_iterator::op_inc(&raw mut begin_2);
            }
            op_shl_char_traits_i8_i8_ptr(os, c")".as_ptr());
            // Print the node type, if any.
            if NodeProperties::IsTyped(n) {
                op_shl_char_traits_i8_i8_ptr(
                    crate::src::compiler::turbofan_types::op_shl(
                        op_shl_char_traits_i8_i8_ptr(os, c"  [Type: ".as_ptr()),
                        NodeProperties::GetType(n),
                    ),
                    c"]".as_ptr(),
                );
            }
            ostream::__Cr_op_shl_fn_54236(os, Some(endl_i8_char_traits_i8));
        }
    }
    os
}

pub unsafe fn PrintIndent(os: *mut ostream, indent: i32) {
    op_shl_char_traits_i8_i8_ptr(os, c"     ".as_ptr());
    for _ in 0..indent {
        op_shl_char_traits_i8_i8_ptr(os, c". ".as_ptr());
    }
}

pub unsafe fn PrintScheduledNode(os: *mut ostream, indent: i32, n: *mut Node) {
    PrintIndent(os, indent);
    op_shl_char_traits_i8_i8_ptr(
        crate::src::compiler::operator::op_shl(
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_u32(op_shl_char_traits_i8_i8_ptr(os, c"#".as_ptr()), Node::id(n)),
                c":".as_ptr(),
            ),
            Node::op(n),
        ),
        c"(".as_ptr(),
    );
    // Print the inputs.
    let mut j: i32 = 0;
    let range_1 = Node::inputs(n);
    let mut begin_1: Node_Inputs_const_iterator = range_1.begin();
    let end_1: Node_Inputs_const_iterator = range_1.end();
    while begin_1.op_ne(end_1) {
        let i: *mut Node = begin_1.op_deref();
        let is_1 = j > 0;
        j = j.wrapping_add(1);
        if is_1 {
            op_shl_char_traits_i8_i8_ptr(os, c", ".as_ptr());
        }
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c"#".as_ptr()), SafeId(i)),
                c":".as_ptr(),
            ),
            SafeMnemonic(i),
        );
        Node_Inputs_const_iterator::op_inc(&raw mut begin_1);
    }
    op_shl_char_traits_i8_i8_ptr(os, c")".as_ptr());
    // Print the node type, if any.
    if NodeProperties::IsTyped(n) {
        op_shl_char_traits_i8_i8_ptr(
            crate::src::compiler::turbofan_types::op_shl(
                op_shl_char_traits_i8_i8_ptr(os, c"  [Type: ".as_ptr()),
                NodeProperties::GetType(n),
            ),
            c"]".as_ptr(),
        );
    }
}

pub unsafe fn PrintScheduledGraph(os: *mut ostream, schedule: *const Schedule) {
    let rpo = Schedule::rpo_order_const(schedule);
    let mut i: usize = 0;
    while i < internal_ZoneVector_BasicBlock_ptr_6b328::size(rpo) {
        let current = *internal_ZoneVector_BasicBlock_ptr_6b328::op_index_const(rpo, i);
        let indent = BasicBlock::loop_depth(current);
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_i32(
                op_shl_char_traits_i8_i8_ptr(os, c"  + Block B".as_ptr()),
                BasicBlock::rpo_number(current),
            ),
            c" (pred:".as_ptr(),
        );
        let range_1: *mut internal_ZoneVector_BasicBlock_ptr_6b328 = BasicBlock::predecessors(current);
        for predecessor in rt::values(
            internal_ZoneVector_BasicBlock_ptr_6b328::begin(range_1),
            internal_ZoneVector_BasicBlock_ptr_6b328::end(range_1),
        ) {
            ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c" B".as_ptr()), BasicBlock::rpo_number(predecessor));
        }
        if BasicBlock::IsLoopHeader(current) {
            ostream::op_shl_i32(
                op_shl_char_traits_i8_i8_ptr(os, c", loop until B".as_ptr()),
                BasicBlock::rpo_number(BasicBlock::loop_end(current)),
            );
        } else if !BasicBlock::loop_header(current).is_null() {
            ostream::op_shl_i32(
                op_shl_char_traits_i8_i8_ptr(os, c", in loop B".as_ptr()),
                BasicBlock::rpo_number(BasicBlock::loop_header(current)),
            );
        }
        ostream::__Cr_op_shl_fn_54236(op_shl_char_traits_i8_i8_ptr(os, c")".as_ptr()), Some(endl_i8_char_traits_i8));
        let mut it = BasicBlock::begin(current) as *const *mut Node;
        while it != BasicBlock::end(current) as *const *mut Node {
            let node = *it;
            PrintScheduledNode(os, indent, node);
            ostream::__Cr_op_shl_fn_54236(os, Some(endl_i8_char_traits_i8));
            it = it.add(1);
        }
        if BasicBlock::SuccessorCount(current) > 0 {
            if !BasicBlock::control_input(current).is_null() {
                PrintScheduledNode(os, indent, BasicBlock::control_input(current));
            } else {
                PrintIndent(os, indent);
                op_shl_char_traits_i8_i8_ptr(os, c"Goto".as_ptr());
            }
            op_shl_char_traits_i8_i8_ptr(os, c" ->".as_ptr());
            let mut isFirst: bool = true;
            let range_2: *mut internal_ZoneVector_BasicBlock_ptr_6b328 = BasicBlock::successors(current);
            for successor in rt::values(
                internal_ZoneVector_BasicBlock_ptr_6b328::begin(range_2),
                internal_ZoneVector_BasicBlock_ptr_6b328::end(range_2),
            ) {
                if isFirst {
                    isFirst = false;
                } else {
                    op_shl_char_traits_i8_i8_ptr(os, c",".as_ptr());
                }
                ostream::op_shl_i32(
                    op_shl_char_traits_i8_i8_ptr(os, c" B".as_ptr()),
                    BasicBlock::rpo_number(successor),
                );
            }
            ostream::__Cr_op_shl_fn_54236(os, Some(endl_i8_char_traits_i8));
        }
        i = i.wrapping_add(1);
    }
}

pub unsafe fn op_shl_LiveRangeAsJSON_ref(os: *mut ostream, live_range_json: *const LiveRangeAsJSON) -> *mut ostream {
    let range: *const LiveRange = (*live_range_json).range_;
    op_shl_char_traits_i8_i8_ptr(
        ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c"{\"id\":".as_ptr()), LiveRange::relative_id(range)),
        c",\"type\":".as_ptr(),
    );
    if LiveRange::HasRegisterAssigned(range) {
        let op = LiveRange::GetAssignedOperand(range);
        op_shl_InstructionOperandAsJSON_ref(
            op_shl_char_traits_i8_i8_ptr(os, c"\"assigned\",\"op\":".as_ptr()),
            &InstructionOperandAsJSON { op_: &raw const op, code_: (*live_range_json).code_ },
        );
    } else if LiveRange::spilled(range) && !TopLevelLiveRange::HasNoSpillType(LiveRange::TopLevel_const(range)) {
        let top = LiveRange::TopLevel_const(range);
        if TopLevelLiveRange::HasSpillOperand(top) {
            op_shl_InstructionOperandAsJSON_ref(
                op_shl_char_traits_i8_i8_ptr(os, c"\"assigned\",\"op\":".as_ptr()),
                &InstructionOperandAsJSON {
                    op_: TopLevelLiveRange::GetSpillOperand(top),
                    code_: (*live_range_json).code_,
                },
            );
        } else {
            let index = SpillRange::assigned_slot(TopLevelLiveRange::GetSpillRange(top));
            op_shl_char_traits_i8_i8_ptr(os, c"\"spilled\",\"op\":".as_ptr());
            if IsFloatingPoint(LiveRange::representation(top as *const LiveRange)) {
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c"\"fp_stack:".as_ptr()), index),
                    c"\"".as_ptr(),
                );
            } else {
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c"\"stack:".as_ptr()), index),
                    c"\"".as_ptr(),
                );
            }
        }
    } else {
        op_shl_char_traits_i8_i8_ptr(os, c"\"none\"".as_ptr());
    }
    op_shl_char_traits_i8_i8_ptr(os, c",\"intervals\":[".as_ptr());
    let mut first: bool = true;
    let range_1: *const UseIntervalVector = LiveRange::intervals(range);
    for interval in rt::each(UseIntervalVector::begin_const(range_1), UseIntervalVector::end_const(range_1)) {
        if first {
            first = false;
        } else {
            op_shl_char_traits_i8_i8_ptr(os, c",".as_ptr());
        }
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_i32(
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), (*interval).start().value()),
                    c",".as_ptr(),
                ),
                (*interval).end().value(),
            ),
            c"]".as_ptr(),
        );
    }
    op_shl_char_traits_i8_i8_ptr(os, c"],\"uses\":[".as_ptr());
    first = true;
    let range_2 = LiveRange::positions(range);
    for at_2 in rt::each(range_2.begin(), range_2.end()) {
        let pos = *at_2 as *const UsePosition;
        if first {
            first = false;
        } else {
            op_shl_char_traits_i8_i8_ptr(os, c",".as_ptr());
        }
        ostream::op_shl_i32(os, UsePosition::pos(pos).value());
    }
    op_shl_char_traits_i8_i8_ptr(os, c"]}".as_ptr());
    os
}

pub unsafe fn op_shl_TopLevelLiveRangeAsJSON_ref(
    os: *mut ostream,
    top_level_live_range_json: *const TopLevelLiveRangeAsJSON,
) -> *mut ostream {
    let vreg = TopLevelLiveRange::vreg((*top_level_live_range_json).range_);
    let mut first: bool = true;
    let mut instruction_range: [i32; 2] = [i32::MAX, -1];
    op_shl_char_traits_i8_i8_ptr(
        ostream::op_shl_i32(
            op_shl_char_traits_i8_i8_ptr(os, c"\"".as_ptr()),
            if vreg > 0 { vreg } else { vreg.wrapping_neg() },
        ),
        c"\":{ \"child_ranges\":[".as_ptr(),
    );
    let mut child = (*top_level_live_range_json).range_ as *const LiveRange;
    while !child.is_null() {
        if !LiveRange::IsEmpty((*top_level_live_range_json).range_ as *const LiveRange) {
            if first {
                first = false;
            } else {
                op_shl_char_traits_i8_i8_ptr(os, c",".as_ptr());
            }
            op_shl_LiveRangeAsJSON_ref(
                os,
                &LiveRangeAsJSON { range_: child, code_: (*top_level_live_range_json).code_ },
            );
            // Record the minimum and maximum positions observed within this
            // TopLevelLiveRange
            let range_1: *const UseIntervalVector = LiveRange::intervals(child);
            for interval in rt::each(UseIntervalVector::begin_const(range_1), UseIntervalVector::end_const(range_1)) {
                if (*interval).start().value() < instruction_range[0] {
                    instruction_range[0] = (*interval).start().value();
                }
                if (*interval).end().value() > instruction_range[1] {
                    instruction_range[1] = (*interval).end().value();
                }
            }
        }
        child = LiveRange::next(child);
    }
    op_shl_char_traits_i8_i8_ptr(os, c"]".as_ptr());
    if TopLevelLiveRange::IsFixed((*top_level_live_range_json).range_) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(os, c", \"is_deferred\": ".as_ptr()),
            if TopLevelLiveRange::IsDeferredFixed((*top_level_live_range_json).range_) {
                c"true".as_ptr()
            } else {
                c"false".as_ptr()
            },
        );
    }
    op_shl_char_traits_i8_i8_ptr(
        ostream::op_shl_i32(
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_i32(
                    op_shl_char_traits_i8_i8_ptr(os, c", \"instruction_range\": [".as_ptr()),
                    instruction_range[0],
                ),
                c",".as_ptr(),
            ),
            instruction_range[1],
        ),
        c"]}".as_ptr(),
    );
    os
}

pub unsafe fn PrintTopLevelLiveRanges(
    os: *mut ostream,
    ranges: *mut ZoneVector_TopLevelLiveRange_ptr,
    code: *const InstructionSequence,
) {
    let mut first: bool = true;
    op_shl_char_traits_i8_i8_ptr(os, c"{".as_ptr());
    for at_1 in rt::each(
        ZoneVector_TopLevelLiveRange_ptr::begin_const(ranges),
        ZoneVector_TopLevelLiveRange_ptr::end_const(ranges),
    ) {
        let range = *at_1 as *const TopLevelLiveRange;
        if !range.is_null() && !LiveRange::IsEmpty(range as *const LiveRange) {
            if first {
                first = false;
            } else {
                op_shl_char_traits_i8_i8_ptr(os, c",".as_ptr());
            }
            op_shl_TopLevelLiveRangeAsJSON_ref(os, &TopLevelLiveRangeAsJSON { range_: range, code_: code });
        }
    }
    op_shl_char_traits_i8_i8_ptr(os, c"}".as_ptr());
}

pub unsafe fn op_shl_RegisterAllocationDataAsJSON_ref(
    os: *mut ostream,
    ac: *const RegisterAllocationDataAsJSON,
) -> *mut ostream {
    op_shl_char_traits_i8_i8_ptr(os, c"\"fixed_double_live_ranges\": ".as_ptr());
    {
        let mut t_1 = rt::room!(ZoneVector_TopLevelLiveRange_ptr);
        ZoneVector_TopLevelLiveRange_ptr::ctor(
            &raw mut t_1,
            RegisterAllocationData::fixed_double_live_ranges_const((*ac).data_),
        );
        PrintTopLevelLiveRanges(os, &raw mut t_1, (*ac).code_);
    }
    op_shl_char_traits_i8_i8_ptr(os, c",\"fixed_live_ranges\": ".as_ptr());
    {
        let mut t_2 = rt::room!(ZoneVector_TopLevelLiveRange_ptr);
        ZoneVector_TopLevelLiveRange_ptr::ctor(
            &raw mut t_2,
            RegisterAllocationData::fixed_live_ranges_const((*ac).data_),
        );
        PrintTopLevelLiveRanges(os, &raw mut t_2, (*ac).code_);
    }
    op_shl_char_traits_i8_i8_ptr(os, c",\"live_ranges\": ".as_ptr());
    {
        let mut t_3 = rt::room!(ZoneVector_TopLevelLiveRange_ptr);
        ZoneVector_TopLevelLiveRange_ptr::ctor(&raw mut t_3, RegisterAllocationData::live_ranges_const((*ac).data_));
        PrintTopLevelLiveRanges(os, &raw mut t_3, (*ac).code_);
    }
    os
}

pub unsafe fn op_shl_AsScheduledGraph_ref(os: *mut ostream, scheduled: *const AsScheduledGraph) -> *mut ostream {
    PrintScheduledGraph(os, (*scheduled).schedule);
    os
}

pub unsafe fn op_shl_InstructionOperandAsJSON_ref(
    os: *mut ostream,
    o: *const InstructionOperandAsJSON,
) -> *mut ostream {
    let op = (*o).op_;
    let code = (*o).code_;
    op_shl_char_traits_i8_i8_ptr(os, c"{".as_ptr());
    match (*op).kind() {
        InstructionOperand::UNALLOCATED => 'switch: {
            let unalloc = UnallocatedOperand::compiler_cast_InstructionOperand_ptr_e45dd(op);
            op_shl_char_traits_i8_i8_ptr(os, c"\"type\": \"unallocated\", ".as_ptr());
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_i32(
                    op_shl_char_traits_i8_i8_ptr(os, c"\"text\": \"v".as_ptr()),
                    (*unalloc).virtual_register(),
                ),
                c"\"".as_ptr(),
            );
            if (*unalloc).basic_policy() as i32 == UnallocatedOperand::FIXED_SLOT as i32 {
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_i32(
                        op_shl_char_traits_i8_i8_ptr(os, c",\"tooltip\": \"FIXED_SLOT: ".as_ptr()),
                        (*unalloc).fixed_slot_index(),
                    ),
                    c"\"".as_ptr(),
                );
                break 'switch;
            }
            match (*unalloc).extended_policy() {
                UnallocatedOperand::NONE => {}
                UnallocatedOperand::FIXED_REGISTER => {
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_Register_const_i8_ptr(
                            op_shl_char_traits_i8_i8_ptr(os, c",\"tooltip\": \"FIXED_REGISTER: ".as_ptr()),
                            RegisterBase_Register_16::from_code((*unalloc).fixed_register_index() as i8),
                        ),
                        c"\"".as_ptr(),
                    );
                }
                UnallocatedOperand::FIXED_FP_REGISTER => {
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_XMMRegister_const_i8_ptr(
                            op_shl_char_traits_i8_i8_ptr(os, c",\"tooltip\": \"FIXED_FP_REGISTER: ".as_ptr()),
                            RegisterBase_XMMRegister_16::from_code((*unalloc).fixed_register_index() as i8),
                        ),
                        c"\"".as_ptr(),
                    );
                }
                UnallocatedOperand::MUST_HAVE_REGISTER => {
                    op_shl_char_traits_i8_i8_ptr(os, c",\"tooltip\": \"MUST_HAVE_REGISTER\"".as_ptr());
                }
                UnallocatedOperand::MUST_HAVE_SLOT => {
                    op_shl_char_traits_i8_i8_ptr(os, c",\"tooltip\": \"MUST_HAVE_SLOT\"".as_ptr());
                }
                UnallocatedOperand::SAME_AS_INPUT => {
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_i32(
                            op_shl_char_traits_i8_i8_ptr(os, c",\"tooltip\": \"SAME_AS_INPUT: ".as_ptr()),
                            (*unalloc).input_index(),
                        ),
                        c"\"".as_ptr(),
                    );
                }
                UnallocatedOperand::REGISTER_OR_SLOT => {
                    op_shl_char_traits_i8_i8_ptr(os, c",\"tooltip\": \"REGISTER_OR_SLOT\"".as_ptr());
                }
                UnallocatedOperand::REGISTER_OR_SLOT_OR_CONSTANT => {
                    op_shl_char_traits_i8_i8_ptr(os, c",\"tooltip\": \"REGISTER_OR_SLOT_OR_CONSTANT\"".as_ptr());
                }
                _ => {}
            }
        }
        InstructionOperand::CONSTANT => {
            let vreg: i32 = (*ConstantOperand::compiler_cast_InstructionOperand_ptr_df8c0(op)).virtual_register();
            op_shl_char_traits_i8_i8_ptr(os, c"\"type\": \"constant\", ".as_ptr());
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c"\"text\": \"v".as_ptr()), vreg),
                c"\",".as_ptr(),
            );
            op_shl_char_traits_i8_i8_ptr(os, c"\"tooltip\": \"".as_ptr());
            rt::large!(tooltip, stringstream);
            stringstream::ctor(tooltip);
            let _tooltip = rt::guard(tooltip);
            crate::src::compiler::backend::instruction::op_shl(
                (tooltip as *mut u8).add(16) as *mut ostream,
                &InstructionSequence::GetConstant(code, vreg),
            );
            {
                let mut range_1 = rt::room!(string);
                stringstream::str__const(&raw mut range_1, tooltip);
                let ___range4 = rt::guard(&raw mut range_1);
                for c in rt::each(string::begin(&raw mut range_1).__i_, string::end(&raw mut range_1).__i_) {
                    op_shl_AsEscapedUC16ForJSON_ref(os, &AsEscapedUC16ForJSON::new(*c as u16));
                }
            }
            op_shl_char_traits_i8_i8_ptr(os, c"\"".as_ptr());
        }
        InstructionOperand::IMMEDIATE => {
            op_shl_char_traits_i8_i8_ptr(os, c"\"type\": \"immediate\", ".as_ptr());
            let imm = ImmediateOperand::compiler_cast_InstructionOperand_ptr_888c7(op);
            match (*imm).type_() {
                ImmediateOperand::INLINE_INT32 => {
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_i32(
                            op_shl_char_traits_i8_i8_ptr(os, c"\"text\": \"#".as_ptr()),
                            (*imm).inline_int32_value(),
                        ),
                        c"\"".as_ptr(),
                    );
                }
                ImmediateOperand::INLINE_INT64 => {
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_isize(
                            op_shl_char_traits_i8_i8_ptr(os, c"\"text\": \"#".as_ptr()),
                            (*imm).inline_int64_value(),
                        ),
                        c"\"".as_ptr(),
                    );
                }
                ImmediateOperand::INDEXED_RPO | ImmediateOperand::INDEXED_IMM => {
                    let index: i32 = (*imm).indexed_value();
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c"\"text\": \"imm:".as_ptr()), index),
                        c"\",".as_ptr(),
                    );
                    op_shl_char_traits_i8_i8_ptr(os, c"\"tooltip\": \"".as_ptr());
                    rt::large!(tooltip, stringstream);
                    stringstream::ctor(tooltip);
                    let _tooltip_2 = rt::guard(tooltip);
                    crate::src::compiler::backend::instruction::op_shl(
                        (tooltip as *mut u8).add(16) as *mut ostream,
                        &InstructionSequence::GetImmediate(code, imm),
                    );
                    {
                        let mut range_2 = rt::room!(string);
                        stringstream::str__const(&raw mut range_2, tooltip);
                        let ___range5 = rt::guard(&raw mut range_2);
                        for c in rt::each(string::begin(&raw mut range_2).__i_, string::end(&raw mut range_2).__i_) {
                            op_shl_AsEscapedUC16ForJSON_ref(os, &AsEscapedUC16ForJSON::new(*c as u16));
                        }
                    }
                    op_shl_char_traits_i8_i8_ptr(os, c"\"".as_ptr());
                }
                _ => {}
            }
        }
        InstructionOperand::ALLOCATED => {
            let allocated = LocationOperand::compiler_cast_InstructionOperand_ptr_def07(op);
            op_shl_char_traits_i8_i8_ptr(os, c"\"type\": \"allocated\", ".as_ptr());
            op_shl_char_traits_i8_i8_ptr(os, c"\"text\": \"".as_ptr());
            if InstructionOperand::IsStackSlot(op) {
                ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c"stack:".as_ptr()), (*allocated).index());
            } else if InstructionOperand::IsFPStackSlot(op) {
                ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c"fp_stack:".as_ptr()), (*allocated).index());
            } else if InstructionOperand::IsRegister(op) {
                if (*allocated).register_code() < RegisterBase_Register_16::kNumRegisters as i32 {
                    op_shl_Register_const_i8_ptr(
                        os,
                        RegisterBase_Register_16::from_code((*allocated).register_code() as i8),
                    );
                } else {
                    op_shl_char_traits_i8_i8_ptr(
                        os,
                        RegisterBase_Register_16::GetSpecialRegisterName((*allocated).register_code()),
                    );
                }
            } else if InstructionOperand::IsDoubleRegister(op) {
                op_shl_XMMRegister_const_i8_ptr(
                    os,
                    RegisterBase_XMMRegister_16::from_code((*allocated).register_code() as i8),
                );
            } else if InstructionOperand::IsFloatRegister(op) {
                op_shl_XMMRegister_const_i8_ptr(
                    os,
                    RegisterBase_XMMRegister_16::from_code((*allocated).register_code() as i8),
                );
            } else if InstructionOperand::IsSimd256Register(op) {
                op_shl_YMMRegister_const_i8_ptr(os, YMMRegister::from_code((*allocated).register_code()));
            } else {
                op_shl_XMMRegister_const_i8_ptr(
                    os,
                    RegisterBase_XMMRegister_16::from_code((*allocated).register_code() as i8),
                );
            }
            op_shl_char_traits_i8_i8_ptr(os, c"\",".as_ptr());
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(os, c"\"tooltip\": \"".as_ptr()),
                    MachineReprToString((*allocated).representation()),
                ),
                c"\"".as_ptr(),
            );
        }
        InstructionOperand::PENDING | InstructionOperand::INVALID => {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        _ => {}
    }
    op_shl_char_traits_i8_i8_ptr(os, c"}".as_ptr());
    os
}

pub unsafe fn op_shl_InstructionAsJSON_ref(os: *mut ostream, i_json: *const InstructionAsJSON) -> *mut ostream {
    let instr = (*i_json).instr_;
    op_shl_char_traits_i8_i8_ptr(os, c"{".as_ptr());
    op_shl_char_traits_i8_i8_ptr(
        ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c"\"id\": ".as_ptr()), (*i_json).index_),
        c",".as_ptr(),
    );
    op_shl_char_traits_i8_i8_ptr(
        op_shl_ArchOpcode_ref(
            op_shl_char_traits_i8_i8_ptr(os, c"\"opcode\": \"".as_ptr()),
            &ArchOpcodeField::decode(Instruction::opcode(instr)),
        ),
        c"\",".as_ptr(),
    );
    op_shl_char_traits_i8_i8_ptr(os, c"\"flags\": \"".as_ptr());
    let fm = FlagsModeField::decode(Instruction::opcode(instr));
    let am = AddressingModeField::decode(Instruction::opcode(instr));
    if am != kMode_None {
        op_shl_AddressingMode_ref(
            op_shl_char_traits_i8_i8_ptr(os, c" : ".as_ptr()),
            &AddressingModeField::decode(Instruction::opcode(instr)),
        );
    }
    if fm as i32 != kFlags_none as i32 {
        op_shl_FlagsCondition_ref(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_FlagsMode_ref(op_shl_char_traits_i8_i8_ptr(os, c" && ".as_ptr()), &raw const fm),
                c" if ".as_ptr(),
            ),
            &FlagsConditionField::decode(Instruction::opcode(instr)),
        );
    }
    op_shl_char_traits_i8_i8_ptr(os, c"\",".as_ptr());
    op_shl_char_traits_i8_i8_ptr(os, c"\"gaps\": [".as_ptr());
    let mut i = Instruction::FIRST_GAP_POSITION as i32;
    while i <= Instruction::LAST_GAP_POSITION as i32 {
        'next: {
            if i != Instruction::FIRST_GAP_POSITION as i32 {
                op_shl_char_traits_i8_i8_ptr(os, c",".as_ptr());
            }
            op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr());
            let pm = *Instruction::parallel_moves_const(instr).offset(i as isize) as *const ParallelMove;
            if pm.is_null() {
                op_shl_char_traits_i8_i8_ptr(os, c"]".as_ptr());
                break 'next;
            }
            let mut first: bool = true;
            let range_1: *const ParallelMove = pm;
            for move_ in rt::values(
                ZoneVector_MoveOperands_ptr::begin_const(range_1 as *const ZoneVector_MoveOperands_ptr),
                ZoneVector_MoveOperands_ptr::end_const(range_1 as *const ZoneVector_MoveOperands_ptr),
            ) {
                if MoveOperands::IsEliminated(move_) {
                    continue;
                }
                if first {
                    first = false;
                } else {
                    op_shl_char_traits_i8_i8_ptr(os, c",".as_ptr());
                }
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_InstructionOperandAsJSON_ref(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_InstructionOperandAsJSON_ref(
                                op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()),
                                &InstructionOperandAsJSON {
                                    op_: MoveOperands::destination(move_),
                                    code_: (*i_json).code_,
                                },
                            ),
                            c",".as_ptr(),
                        ),
                        &InstructionOperandAsJSON { op_: MoveOperands::source(move_), code_: (*i_json).code_ },
                    ),
                    c"]".as_ptr(),
                );
            }
            op_shl_char_traits_i8_i8_ptr(os, c"]".as_ptr());
        }
        i = i.wrapping_add(1);
    }
    op_shl_char_traits_i8_i8_ptr(os, c"],".as_ptr());
    op_shl_char_traits_i8_i8_ptr(os, c"\"outputs\": [".as_ptr());
    let mut need_comma: bool = false;
    let mut i: usize = 0;
    while i < Instruction::OutputCount(instr) {
        if need_comma {
            op_shl_char_traits_i8_i8_ptr(os, c",".as_ptr());
        }
        need_comma = true;
        op_shl_InstructionOperandAsJSON_ref(
            os,
            &InstructionOperandAsJSON { op_: Instruction::OutputAt_const(instr, i), code_: (*i_json).code_ },
        );
        i = i.wrapping_add(1);
    }
    op_shl_char_traits_i8_i8_ptr(os, c"],".as_ptr());
    op_shl_char_traits_i8_i8_ptr(os, c"\"inputs\": [".as_ptr());
    need_comma = false;
    let mut i: usize = 0;
    while i < Instruction::InputCount(instr) {
        if need_comma {
            op_shl_char_traits_i8_i8_ptr(os, c",".as_ptr());
        }
        need_comma = true;
        op_shl_InstructionOperandAsJSON_ref(
            os,
            &InstructionOperandAsJSON { op_: Instruction::InputAt_const(instr, i), code_: (*i_json).code_ },
        );
        i = i.wrapping_add(1);
    }
    op_shl_char_traits_i8_i8_ptr(os, c"],".as_ptr());
    op_shl_char_traits_i8_i8_ptr(os, c"\"temps\": [".as_ptr());
    need_comma = false;
    let mut i: usize = 0;
    while i < Instruction::TempCount(instr) {
        if need_comma {
            op_shl_char_traits_i8_i8_ptr(os, c",".as_ptr());
        }
        need_comma = true;
        op_shl_InstructionOperandAsJSON_ref(
            os,
            &InstructionOperandAsJSON { op_: Instruction::TempAt_const(instr, i), code_: (*i_json).code_ },
        );
        i = i.wrapping_add(1);
    }
    op_shl_char_traits_i8_i8_ptr(os, c"]".as_ptr());
    op_shl_char_traits_i8_i8_ptr(os, c"}".as_ptr());
    os
}

pub unsafe fn op_shl_InstructionBlockAsJSON_ref(os: *mut ostream, b: *const InstructionBlockAsJSON) -> *mut ostream {
    let block = (*b).block_;
    let code = (*b).code_;
    op_shl_char_traits_i8_i8_ptr(os, c"{".as_ptr());
    op_shl_char_traits_i8_i8_ptr(
        op_shl_RpoNumber_ref(
            op_shl_char_traits_i8_i8_ptr(os, c"\"id\": ".as_ptr()),
            &InstructionBlock::rpo_number(block),
        ),
        c",".as_ptr(),
    );
    op_shl_char_traits_i8_i8_ptr(
        op_shl_char_traits_i8_i8_ptr(os, c"\"deferred\": ".as_ptr()),
        if InstructionBlock::IsDeferred(block) { c"true".as_ptr() } else { c"false".as_ptr() },
    );
    op_shl_char_traits_i8_i8_ptr(os, c",".as_ptr());
    op_shl_char_traits_i8_i8_ptr(
        ostream::op_shl_bool(
            op_shl_char_traits_i8_i8_ptr(os, c"\"loop_header\": ".as_ptr()),
            InstructionBlock::IsLoopHeader(block),
        ),
        c",".as_ptr(),
    );
    if InstructionBlock::IsLoopHeader(block) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_RpoNumber_ref(
                op_shl_char_traits_i8_i8_ptr(os, c"\"loop_end\": ".as_ptr()),
                &InstructionBlock::loop_end(block),
            ),
            c",".as_ptr(),
        );
    }
    op_shl_char_traits_i8_i8_ptr(os, c"\"predecessors\": [".as_ptr());
    let mut need_comma: bool = false;
    let range_1: *const ZoneVector_RpoNumber = InstructionBlock::predecessors_const(block);
    for pred in rt::values(ZoneVector_RpoNumber::begin_const(range_1), ZoneVector_RpoNumber::end_const(range_1)) {
        if need_comma {
            op_shl_char_traits_i8_i8_ptr(os, c",".as_ptr());
        }
        need_comma = true;
        ostream::op_shl_i32(os, pred.ToInt());
    }
    op_shl_char_traits_i8_i8_ptr(os, c"],".as_ptr());
    op_shl_char_traits_i8_i8_ptr(os, c"\"successors\": [".as_ptr());
    need_comma = false;
    let range_2: *const ZoneVector_RpoNumber = InstructionBlock::successors_const(block);
    for succ in rt::values(ZoneVector_RpoNumber::begin_const(range_2), ZoneVector_RpoNumber::end_const(range_2)) {
        if need_comma {
            op_shl_char_traits_i8_i8_ptr(os, c",".as_ptr());
        }
        need_comma = true;
        ostream::op_shl_i32(os, succ.ToInt());
    }
    op_shl_char_traits_i8_i8_ptr(os, c"],".as_ptr());
    op_shl_char_traits_i8_i8_ptr(os, c"\"phis\": [".as_ptr());
    let mut needs_comma: bool = false;
    let mut json_op = InstructionOperandAsJSON { op_: std::ptr::null::<InstructionOperand>(), code_: code };
    let range_3: *const ZoneVector_PhiInstruction_ptr = InstructionBlock::phis(block);
    for at_3 in rt::each(ZoneVector_PhiInstruction_ptr::begin(range_3), ZoneVector_PhiInstruction_ptr::end(range_3)) {
        let phi = *at_3 as *const PhiInstruction;
        if needs_comma {
            op_shl_char_traits_i8_i8_ptr(os, c",".as_ptr());
        }
        needs_comma = true;
        json_op.op_ = PhiInstruction::output_const(phi);
        op_shl_char_traits_i8_i8_ptr(
            op_shl_InstructionOperandAsJSON_ref(
                op_shl_char_traits_i8_i8_ptr(os, c"{\"output\" : ".as_ptr()),
                &raw const json_op,
            ),
            c",".as_ptr(),
        );
        op_shl_char_traits_i8_i8_ptr(os, c"\"operands\": [".as_ptr());
        let mut op_needs_comma: bool = false;
        let range_4: *const IntVector = PhiInstruction::operands(phi);
        for input in rt::values(IntVector::begin_const(range_4), IntVector::end_const(range_4)) {
            if op_needs_comma {
                op_shl_char_traits_i8_i8_ptr(os, c",".as_ptr());
            }
            op_needs_comma = true;
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c"\"v".as_ptr()), input),
                c"\"".as_ptr(),
            );
        }
        op_shl_char_traits_i8_i8_ptr(os, c"]}".as_ptr());
    }
    op_shl_char_traits_i8_i8_ptr(os, c"],".as_ptr());
    op_shl_char_traits_i8_i8_ptr(os, c"\"instructions\": [".as_ptr());
    let mut json_instr = InstructionAsJSON { index_: -1, instr_: std::ptr::null::<Instruction>(), code_: code };
    need_comma = false;
    let mut j = InstructionBlock::first_instruction_index(block);
    while j <= InstructionBlock::last_instruction_index(block) {
        if need_comma {
            op_shl_char_traits_i8_i8_ptr(os, c",".as_ptr());
        }
        need_comma = true;
        json_instr.index_ = j;
        json_instr.instr_ = InstructionSequence::InstructionAt(code, j);
        op_shl_InstructionAsJSON_ref(os, &raw const json_instr);
        j = j.wrapping_add(1);
    }
    op_shl_char_traits_i8_i8_ptr(os, c"]".as_ptr());
    op_shl_char_traits_i8_i8_ptr(os, c"}".as_ptr());
    os
}

pub unsafe fn op_shl_InstructionSequenceAsJSON_ref(
    os: *mut ostream,
    s: *const InstructionSequenceAsJSON,
) -> *mut ostream {
    let code = (*s).sequence_;
    op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr());
    let mut need_comma: bool = false;
    let mut i: i32 = 0;
    while i < InstructionSequence::InstructionBlockCount(code) {
        if need_comma {
            op_shl_char_traits_i8_i8_ptr(os, c",".as_ptr());
        }
        need_comma = true;
        op_shl_InstructionBlockAsJSON_ref(
            os,
            &InstructionBlockAsJSON {
                block_: InstructionSequence::InstructionBlockAt_const(code, RpoNumber::FromInt(i)),
                code_: code,
            },
        );
        i = i.wrapping_add(1);
    }
    op_shl_char_traits_i8_i8_ptr(os, c"]".as_ptr());
    os
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboJsonFile_vtable {
    pub destroy: unsafe extern "C" fn(*mut TurboJsonFile),
    pub delete: unsafe extern "C" fn(*mut TurboJsonFile),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboJsonFile {
    pub vptr: *const rt::Table,
    pub __sb_: filebuf,
    pub base: ios,
}

impl rt::Destroy for TurboJsonFile {
    #[inline(always)]
    unsafe fn destroy(this: *mut TurboJsonFile) { TurboJsonFile::dtor(this) }
}

unsafe extern "C" fn TurboJsonFile_VTABLE_0(p0: *mut TurboJsonFile) { TurboJsonFile::dtor(p0) }
unsafe extern "C" fn TurboJsonFile_VTABLE_1(p0: *mut TurboJsonFile) {
    TurboJsonFile::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn TurboJsonFile_VTABLE_2(p0: *mut ios) {
    TurboJsonFile::dtor((p0 as *mut u8).sub(176) as *mut TurboJsonFile)
}
unsafe extern "C" fn TurboJsonFile_VTABLE_3(p0: *mut ios) {
    TurboJsonFile::dtor((p0 as *mut u8).sub(176) as *mut TurboJsonFile);
    rt::operator_delete((p0 as *mut u8).sub(176) as *mut rt::c_void);
}
pub static TurboJsonFile_VTABLE: rt::Const<(rt::VTableOf<TurboJsonFile_vtable, 1>, rt::VTableOf<ios_vtable, 1>)> =
    rt::Const::new((
        rt::VTableOf {
            offsets: [176],
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots: TurboJsonFile_vtable { destroy: TurboJsonFile_VTABLE_0, delete: TurboJsonFile_VTABLE_1 },
        },
        rt::VTableOf {
            offsets: [-176],
            offset_to_top: -176,
            type_info: std::ptr::null(),
            slots: ios_vtable { destroy: TurboJsonFile_VTABLE_2, delete: TurboJsonFile_VTABLE_3 },
        },
    ));

unsafe extern "C" fn TurboJsonFile_VTT_0(p0: *mut ofstream) { ofstream::dtor(p0) }
unsafe extern "C" fn TurboJsonFile_VTT_1(p0: *mut ofstream) {
    ofstream::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn TurboJsonFile_VTT_2(p0: *mut ios) { ofstream::dtor((p0 as *mut u8).sub(176) as *mut ofstream) }
unsafe extern "C" fn TurboJsonFile_VTT_3(p0: *mut ios) {
    ofstream::dtor((p0 as *mut u8).sub(176) as *mut ofstream);
    rt::operator_delete((p0 as *mut u8).sub(176) as *mut rt::c_void);
}
unsafe extern "C" fn TurboJsonFile_VTT_4(p0: *mut ostream) { ostream::dtor(p0) }
unsafe extern "C" fn TurboJsonFile_VTT_5(p0: *mut ostream) {
    ostream::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn TurboJsonFile_VTT_6(p0: *mut ios) { ostream::dtor((p0 as *mut u8).sub(176) as *mut ostream) }
unsafe extern "C" fn TurboJsonFile_VTT_7(p0: *mut ios) {
    ostream::dtor((p0 as *mut u8).sub(176) as *mut ostream);
    rt::operator_delete((p0 as *mut u8).sub(176) as *mut rt::c_void);
}
static TurboJsonFile_VTT_TABLES: rt::Const<(
    rt::VTableOf<ofstream_vtable, 1>,
    rt::VTableOf<ios_vtable, 1>,
    rt::VTableOf<ostream_vtable, 1>,
    rt::VTableOf<ios_vtable, 1>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [176],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ofstream_vtable { destroy: TurboJsonFile_VTT_0, delete: TurboJsonFile_VTT_1 },
    },
    rt::VTableOf {
        offsets: [-176],
        offset_to_top: -176,
        type_info: std::ptr::null(),
        slots: ios_vtable { destroy: TurboJsonFile_VTT_2, delete: TurboJsonFile_VTT_3 },
    },
    rt::VTableOf {
        offsets: [176],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ostream_vtable { destroy: TurboJsonFile_VTT_4, delete: TurboJsonFile_VTT_5 },
    },
    rt::VTableOf {
        offsets: [-176],
        offset_to_top: -176,
        type_info: std::ptr::null(),
        slots: ios_vtable { destroy: TurboJsonFile_VTT_6, delete: TurboJsonFile_VTT_7 },
    },
));
pub static TurboJsonFile_VTT: rt::Const<[*const rt::Table; 6]> = rt::Const::new([
    &raw const TurboJsonFile_VTABLE.0.0.slots as *const rt::Table,
    &raw const TurboJsonFile_VTT_TABLES.0.0.slots as *const rt::Table,
    &raw const TurboJsonFile_VTT_TABLES.0.2.slots as *const rt::Table,
    &raw const TurboJsonFile_VTT_TABLES.0.3.slots as *const rt::Table,
    &raw const TurboJsonFile_VTT_TABLES.0.1.slots as *const rt::Table,
    &raw const TurboJsonFile_VTABLE.0.1.slots as *const rt::Table,
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboCfgFile_vtable {
    pub destroy: unsafe extern "C" fn(*mut TurboCfgFile),
    pub delete: unsafe extern "C" fn(*mut TurboCfgFile),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboCfgFile {
    pub vptr: *const rt::Table,
    pub __sb_: filebuf,
    pub base: ios,
}

impl rt::Destroy for TurboCfgFile {
    #[inline(always)]
    unsafe fn destroy(this: *mut TurboCfgFile) { TurboCfgFile::dtor(this) }
}

unsafe extern "C" fn TurboCfgFile_VTT_0(p0: *mut ofstream) { ofstream::dtor(p0) }
unsafe extern "C" fn TurboCfgFile_VTT_1(p0: *mut ofstream) {
    ofstream::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn TurboCfgFile_VTT_2(p0: *mut ios) { ofstream::dtor((p0 as *mut u8).sub(176) as *mut ofstream) }
unsafe extern "C" fn TurboCfgFile_VTT_3(p0: *mut ios) {
    ofstream::dtor((p0 as *mut u8).sub(176) as *mut ofstream);
    rt::operator_delete((p0 as *mut u8).sub(176) as *mut rt::c_void);
}
unsafe extern "C" fn TurboCfgFile_VTT_4(p0: *mut ostream) { ostream::dtor(p0) }
unsafe extern "C" fn TurboCfgFile_VTT_5(p0: *mut ostream) {
    ostream::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn TurboCfgFile_VTT_6(p0: *mut ios) { ostream::dtor((p0 as *mut u8).sub(176) as *mut ostream) }
unsafe extern "C" fn TurboCfgFile_VTT_7(p0: *mut ios) {
    ostream::dtor((p0 as *mut u8).sub(176) as *mut ostream);
    rt::operator_delete((p0 as *mut u8).sub(176) as *mut rt::c_void);
}
static TurboCfgFile_VTT_TABLES: rt::Const<(
    rt::VTableOf<ofstream_vtable, 1>,
    rt::VTableOf<ios_vtable, 1>,
    rt::VTableOf<ostream_vtable, 1>,
    rt::VTableOf<ios_vtable, 1>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [176],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ofstream_vtable { destroy: TurboCfgFile_VTT_0, delete: TurboCfgFile_VTT_1 },
    },
    rt::VTableOf {
        offsets: [-176],
        offset_to_top: -176,
        type_info: std::ptr::null(),
        slots: ios_vtable { destroy: TurboCfgFile_VTT_2, delete: TurboCfgFile_VTT_3 },
    },
    rt::VTableOf {
        offsets: [176],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ostream_vtable { destroy: TurboCfgFile_VTT_4, delete: TurboCfgFile_VTT_5 },
    },
    rt::VTableOf {
        offsets: [-176],
        offset_to_top: -176,
        type_info: std::ptr::null(),
        slots: ios_vtable { destroy: TurboCfgFile_VTT_6, delete: TurboCfgFile_VTT_7 },
    },
));
pub static TurboCfgFile_VTT: rt::Const<[*const rt::Table; 6]> = rt::Const::new([
    &raw const TurboCfgFile_VTABLE.0.0.slots as *const rt::Table,
    &raw const TurboCfgFile_VTT_TABLES.0.0.slots as *const rt::Table,
    &raw const TurboCfgFile_VTT_TABLES.0.2.slots as *const rt::Table,
    &raw const TurboCfgFile_VTT_TABLES.0.3.slots as *const rt::Table,
    &raw const TurboCfgFile_VTT_TABLES.0.1.slots as *const rt::Table,
    &raw const TurboCfgFile_VTABLE.0.1.slots as *const rt::Table,
]);

unsafe extern "C" fn TurboCfgFile_VTABLE_0(p0: *mut TurboCfgFile) { TurboCfgFile::dtor(p0) }
unsafe extern "C" fn TurboCfgFile_VTABLE_1(p0: *mut TurboCfgFile) {
    TurboCfgFile::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn TurboCfgFile_VTABLE_2(p0: *mut ios) {
    TurboCfgFile::dtor((p0 as *mut u8).sub(176) as *mut TurboCfgFile)
}
unsafe extern "C" fn TurboCfgFile_VTABLE_3(p0: *mut ios) {
    TurboCfgFile::dtor((p0 as *mut u8).sub(176) as *mut TurboCfgFile);
    rt::operator_delete((p0 as *mut u8).sub(176) as *mut rt::c_void);
}
pub static TurboCfgFile_VTABLE: rt::Const<(rt::VTableOf<TurboCfgFile_vtable, 1>, rt::VTableOf<ios_vtable, 1>)> =
    rt::Const::new((
        rt::VTableOf {
            offsets: [176],
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots: TurboCfgFile_vtable { destroy: TurboCfgFile_VTABLE_0, delete: TurboCfgFile_VTABLE_1 },
        },
        rt::VTableOf {
            offsets: [-176],
            offset_to_top: -176,
            type_info: std::ptr::null(),
            slots: ios_vtable { destroy: TurboCfgFile_VTABLE_2, delete: TurboCfgFile_VTABLE_3 },
        },
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourcePositionAsJSON {
    pub sp: *const SourcePosition,
}

impl SourcePositionAsJSON {
    #[inline]
    pub unsafe fn new(sp: *const SourcePosition) -> Self { Self { sp } }
}

#[inline(always)]
pub unsafe fn AsJSON_SourcePosition_ref(sp: *const SourcePosition) -> SourcePositionAsJSON {
    SourcePositionAsJSON::new(sp)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeOriginAsJSON {
    pub no: *const NodeOrigin,
}

impl NodeOriginAsJSON {
    #[inline]
    pub unsafe fn new(no: *const NodeOrigin) -> Self { Self { no } }
}

#[inline(always)]
pub unsafe fn AsJSON(no: *const NodeOrigin) -> NodeOriginAsJSON { NodeOriginAsJSON::new(no) }

// Small helper that deduplicates SharedFunctionInfos.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceIdAssigner {
    pub printed_: vector_Handle_SharedFunctionInfo,
    pub source_ids_: vector_i32,
}

impl rt::Destroy for SourceIdAssigner {
    #[inline(always)]
    unsafe fn destroy(this: *mut SourceIdAssigner) { SourceIdAssigner::dtor(this) }
}

impl SourceIdAssigner {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_i32::dtor(&raw mut (*this).source_ids_);
        vector_Handle_SharedFunctionInfo::dtor(&raw mut (*this).printed_);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, size: usize) {
        (*this).printed_ = vector_Handle_SharedFunctionInfo::new();
        (*this).source_ids_ = vector_i32::new();
        vector_Handle_SharedFunctionInfo::reserve(&raw mut (*this).printed_, size);
        vector_i32::reserve(&raw mut (*this).source_ids_, size);
    }

    #[inline]
    pub unsafe fn GetIdAt(this: *const Self, pos: usize) -> i32 {
        *vector_i32::op_index_const(&raw const (*this).source_ids_, pos)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSONGraphWriter_vtable {
    pub GetType: unsafe fn(*mut JSONGraphWriter, *mut Node) -> __Cr_optional_Type_d4014,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSONGraphWriter {
    pub vptr: *const rt::Table,
    pub os_: *mut ostream,
    pub zone_: *mut Zone,
    pub graph_: *const TFGraph,
    pub positions_: *const SourcePositionTable,
    pub origins_: *const NodeOriginTable,
    pub first_node_: bool,
    pub first_edge_: bool,
}

pub static JSONGraphWriter_VTABLE: rt::Const<(rt::VTable<JSONGraphWriter_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSONGraphWriter_vtable { GetType: JSONGraphWriter::GetType },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphAsJSON {
    pub graph: *const TFGraph,
    pub positions: *const SourcePositionTable,
    pub origins: *const NodeOriginTable,
}

impl GraphAsJSON {
    #[inline]
    pub unsafe fn new(g: *const TFGraph, p: *mut SourcePositionTable, o: *mut NodeOriginTable) -> Self {
        Self { graph: g, positions: p, origins: o }
    }
}

#[inline(always)]
pub unsafe fn AsJSON_TFGraph_ref(
    g: *const TFGraph,
    p: *mut SourcePositionTable,
    o: *mut NodeOriginTable,
) -> GraphAsJSON {
    GraphAsJSON::new(g, p, o)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsRPO {
    pub graph: *const TFGraph,
}

impl AsRPO {
    #[inline]
    pub unsafe fn new(g: *const TFGraph) -> Self { Self { graph: g } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsC1VCompilation {
    pub info_: *const OptimizedCompilationInfo,
}

impl AsC1VCompilation {
    #[inline]
    pub unsafe fn new(info: *const OptimizedCompilationInfo) -> Self { Self { info_: info } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsScheduledGraph {
    pub schedule: *const Schedule,
}

impl AsScheduledGraph {
    #[inline]
    pub unsafe fn new(schedule: *const Schedule) -> Self { Self { schedule } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsC1V {
    pub schedule_: *const Schedule,
    pub instructions_: *const InstructionSequence,
    pub positions_: *const SourcePositionTable,
    pub phase_: *const i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsC1VRegisterAllocationData {
    pub phase_: *const i8,
    pub data_: *const RegisterAllocationData,
}

impl AsC1VRegisterAllocationData {
    #[inline]
    pub unsafe fn new(phase: *const i8, data: *const RegisterAllocationData) -> Self {
        Self { phase_: phase, data_: data }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRangeAsJSON {
    pub range_: *const LiveRange,
    pub code_: *const InstructionSequence,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TopLevelLiveRangeAsJSON {
    pub range_: *const TopLevelLiveRange,
    pub code_: *const InstructionSequence,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocationDataAsJSON {
    pub data_: *const RegisterAllocationData,
    pub code_: *const InstructionSequence,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionOperandAsJSON {
    pub op_: *const InstructionOperand,
    pub code_: *const InstructionSequence,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionAsJSON {
    pub index_: i32,
    pub instr_: *const Instruction,
    pub code_: *const InstructionSequence,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionBlockAsJSON {
    pub block_: *const InstructionBlock,
    pub code_: *const InstructionSequence,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionSequenceAsJSON {
    pub sequence_: *const InstructionSequence,
}
