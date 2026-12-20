// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/profiler/profiler-listener.cc, src/profiler/profiler-listener.h

use crate::include::v8_profiler::{
    CpuProfileDeoptFrame, CpuProfileNode, CpuProfilingNamingMode, kDebugNaming, kStandardNaming,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::unique_ptr::unique_ptr_i8_array;
use crate::lib::string_view::string_view;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::unique_array::UniqueArray_i8;
use crate::src::base::vector::{VectorOf_const_i8, Vector_const_i8};
use crate::src::baseline::bytecode_offset_iterator::BytecodeOffsetIterator;
use crate::src::codegen::bailout_reason::GetBailoutReason;
use crate::src::codegen::reloc_info::{RelocInfo, RelocIterator, RelocIteratorBase_RelocInfo};
use crate::src::codegen::source_position::{SourcePosition, SourcePositionInfo};
use crate::src::codegen::source_position_table::SourcePositionTableIterator;
use crate::src::common::globals::{DeoptimizeKind, kNoSourcePosition};
use crate::src::copies::base::flags::Flags;
use crate::src::copies::lib::__algorithm::copy::copy_const_i8_ptr_i8_ptr;
use crate::src::copies::lib::__hash_table::op_ne___hash_const_iterator_f7d7_ref;
use crate::src::copies::lib::__memory::unique_ptr::{
    make_unique_7823, unique_ptr_BytecodeOffsetIterator, unique_ptr_SourcePositionTable,
};
use crate::src::copies::lib::__vector::vector::{ProfileStackTrace, vector_SourcePositionInfo};
use crate::src::copies::lib::unordered_map::unordered_map_i32_ProfileStackTrace;
use crate::src::copies::lib::unordered_set::unordered_set_CodeEntry_ptr_Hasher_Equals;
use crate::src::deoptimizer::deoptimize_reason::DeoptimizeReasonToString;
use crate::src::deoptimizer::deoptimizer::Deoptimizer;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{
    DirectHandle_AbstractCode, DirectHandle_Code, DirectHandle_Name, DirectHandle_Script,
    DirectHandle_SharedFunctionInfo, DirectHandle_String_, HandleScope, Handle_BytecodeArray, Handle_TrustedByteArray,
};
use crate::src::logging::code_events::{LogEventListener, LogEventListener_CodeTag, log_event_listener_code_tag};
use crate::src::objects::abstract_code::AbstractCode;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::{Cast_Name_Object_Tagged, Cast_Script_HeapObject_Tagged, Cast_String__Name_Tagged};
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::code_kind;
use crate::src::objects::heap_object::{IsName, IsScript_Tagged_HeapObject, IsString_Tagged_HeapObject};
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::script::{Script, Script_PositionInfo, script_offset_flag};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::{
    Tagged_BytecodeArray, Tagged_Code, Tagged_InstructionStream, Tagged_Name, Tagged_Object, Tagged_SharedFunctionInfo,
};
use crate::src::profiler::cpu_profiler::{
    CodeCreateEventRecord, CodeDeoptEventRecord, CodeDisableOptEventRecord, CodeEventsContainer, CodeMoveEventRecord,
    code_event_record_type,
};
use crate::src::profiler::profile_generator::{
    CodeEntry, CodeEntryAndPosition, CodeEntryStorage, CodeEntry_CodeType, CodeEntry_kEmptyResourceName, LineAndColumn,
    SourcePositionTable, code_entry_code_type,
};
use crate::src::profiler::strings_storage::StringsStorage;
use crate::src::profiler::weak_code_registry::{
    WeakCodeRegistry, WeakCodeRegistry_Listener, WeakCodeRegistry_Listener_vtable,
};
use crate::src::utils::allocation::Malloced;
use crate::src::wasm::wasm_code_manager::WasmCode;

impl ProfilerListener {
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        observer: *mut CodeEventObserver,
        code_entry_storage: *mut CodeEntryStorage,
        weak_code_registry: *mut WeakCodeRegistry,
        naming_mode: CpuProfilingNamingMode,
    ) {
        *(this as *mut LogEventListener) = LogEventListener::new();
        (*this).base_Listener = WeakCodeRegistry_Listener::new();
        (*this).base_LogEventListener.vptr = &raw const ProfilerListener_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_Listener.vptr = &raw const ProfilerListener_VTABLE.0.1.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        (*this).observer_ = observer;
        (*this).code_entries_ = code_entry_storage;
        (*this).weak_code_registry_ = weak_code_registry;
        (*this).naming_mode_ = naming_mode;
    }

    pub unsafe fn dtor(this: *mut Self) {
        (*this).base_LogEventListener.vptr = &raw const ProfilerListener_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_Listener.vptr = &raw const ProfilerListener_VTABLE.0.1.slots as *const rt::Table;
        LogEventListener::dtor(this as *mut LogEventListener);
    }

    pub unsafe fn CodeCreateEvent(
        this: *mut Self,
        tag: LogEventListener_CodeTag,
        code: DirectHandle_AbstractCode,
        name: *const i8,
    ) {
        let mut evt_rec = rt::room!(CodeEventsContainer);
        CodeEventsContainer::ctor(&raw mut evt_rec, code_event_record_type::kCodeCreation);
        let rec: *mut CodeCreateEventRecord = evt_rec.CodeCreateEventRecord_();
        (*rec).instruction_start = AbstractCode::InstructionStart(code.op_arrow().op_arrow().op_arrow());
        let mut t_6: *mut rt::c_void = std::ptr::null_mut::<rt::c_void>();
        let a_2 = Self::GetName(this, name);
        let a_4 =
            LineAndColumn { line: CpuProfileNode::kNoLineNumberInfo, column: CpuProfileNode::kNoColumnNumberInfo };
        (*rec).entry =
            CodeEntryStorage::Create_CodeTag_ref_be9b(tag, a_2, *CodeEntry_kEmptyResourceName.p(), a_4, &raw mut t_6);
        (*rec).instruction_size = AbstractCode::InstructionSize(code.op_arrow().op_arrow().op_arrow()) as u32;
        WeakCodeRegistry::Track((*this).weak_code_registry_, (*rec).entry, code);
        Self::DispatchCodeEvent(this, &raw const evt_rec);
    }

    pub unsafe fn CodeCreateEvent_DirectHandle_Name(
        this: *mut Self,
        tag: LogEventListener_CodeTag,
        code: DirectHandle_AbstractCode,
        name: DirectHandle_Name,
    ) {
        let mut evt_rec = rt::room!(CodeEventsContainer);
        CodeEventsContainer::ctor(&raw mut evt_rec, code_event_record_type::kCodeCreation);
        let rec: *mut CodeCreateEventRecord = evt_rec.CodeCreateEventRecord_();
        (*rec).instruction_start = AbstractCode::InstructionStart(code.op_arrow().op_arrow().op_arrow());
        let mut t_6: *mut rt::c_void = std::ptr::null_mut::<rt::c_void>();
        let a_2 = Self::GetName_Tagged_Name(this, name.op_deref());
        let a_4 =
            LineAndColumn { line: CpuProfileNode::kNoLineNumberInfo, column: CpuProfileNode::kNoColumnNumberInfo };
        (*rec).entry =
            CodeEntryStorage::Create_CodeTag_ref_be9b(tag, a_2, *CodeEntry_kEmptyResourceName.p(), a_4, &raw mut t_6);
        (*rec).instruction_size = AbstractCode::InstructionSize(code.op_arrow().op_arrow().op_arrow()) as u32;
        WeakCodeRegistry::Track((*this).weak_code_registry_, (*rec).entry, code);
        Self::DispatchCodeEvent(this, &raw const evt_rec);
    }

    pub unsafe fn internal_CodeCreateEvent_CodeTag_DirectHandle_AbstractCode_DirectHandle__7ce72(
        this: *mut Self,
        tag: LogEventListener_CodeTag,
        code: DirectHandle_AbstractCode,
        shared: DirectHandle_SharedFunctionInfo,
        script_name: DirectHandle_Name,
    ) {
        let mut evt_rec = rt::room!(CodeEventsContainer);
        CodeEventsContainer::ctor(&raw mut evt_rec, code_event_record_type::kCodeCreation);
        let rec: *mut CodeCreateEventRecord = evt_rec.CodeCreateEventRecord_();
        (*rec).instruction_start = AbstractCode::InstructionStart(code.op_arrow().op_arrow().op_arrow());
        {
            rt::temp!(t_6, unique_ptr_i8_array);
            let mut t_7: *mut rt::c_void = std::ptr::null_mut::<rt::c_void>();
            *t_6.p() = SharedFunctionInfo::DebugNameCStr(shared.op_arrow().op_arrow().op_arrow());
            let a_2 = Self::GetName(this, (*t_6.live()).get());
            let a_3 =
                Self::GetName_Tagged_Name(this, Self::InferScriptName(this, script_name.op_deref(), shared.op_deref()));
            let a_4 =
                LineAndColumn { line: CpuProfileNode::kNoLineNumberInfo, column: CpuProfileNode::kNoColumnNumberInfo };
            (*rec).entry = CodeEntryStorage::Create_CodeTag_ref_355c(tag, a_2, a_3, a_4, &raw mut t_7);
        }
        CodeEntry::FillFunctionInfo((*rec).entry, shared.op_deref());
        (*rec).instruction_size = AbstractCode::InstructionSize(code.op_arrow().op_arrow().op_arrow()) as u32;
        WeakCodeRegistry::Track((*this).weak_code_registry_, (*rec).entry, code);
        Self::DispatchCodeEvent(this, &raw const evt_rec);
    }
}

pub unsafe fn GetOrInsertCachedEntry(
    entries: *mut unordered_set_CodeEntry_ptr_Hasher_Equals,
    search_value: *mut CodeEntry,
    storage: *mut CodeEntryStorage,
) -> *mut CodeEntry {
    let it = unordered_set_CodeEntry_ptr_Hasher_Equals::find(entries, &raw const search_value);
    if op_ne___hash_const_iterator_f7d7_ref(it, unordered_set_CodeEntry_ptr_Hasher_Equals::end(entries)) {
        CodeEntryStorage::DecRef(storage, search_value);
        return *it.op_deref();
    }
    unordered_set_CodeEntry_ptr_Hasher_Equals::insert(entries, &raw const search_value);
    search_value
}

impl ProfilerListener {
    pub unsafe fn internal_CodeCreateEvent_CodeTag_DirectHandle_AbstractCode_DirectHandle__2050d(
        this: *mut Self,
        tag: LogEventListener_CodeTag,
        abstract_code: DirectHandle_AbstractCode,
        shared: DirectHandle_SharedFunctionInfo,
        script_name: DirectHandle_Name,
        line: i32,
        column: i32,
    ) {
        let mut evt_rec = rt::room!(CodeEventsContainer);
        CodeEventsContainer::ctor(&raw mut evt_rec, code_event_record_type::kCodeCreation);
        let rec: *mut CodeCreateEventRecord = evt_rec.CodeCreateEventRecord_();
        (*rec).instruction_start = AbstractCode::InstructionStart(abstract_code.op_arrow().op_arrow().op_arrow());
        let mut line_table = unique_ptr_SourcePositionTable::new_8630();
        let _line_table = rt::guard(&raw mut line_table);
        let mut inline_stacks = unordered_map_i32_ProfileStackTrace::new();
        let _inline_stacks = rt::guard(&raw mut inline_stacks);
        let mut cached_inline_entries = unordered_set_CodeEntry_ptr_Hasher_Equals::new();
        let _cached_inline_entries = rt::guard(&raw mut cached_inline_entries);
        let mut is_shared_cross_origin: bool = false;
        if IsScript_Tagged_HeapObject(SharedFunctionInfo::script(shared.op_arrow().op_arrow().op_arrow())) {
            let script = DirectHandle_Script::new_Tagged_Script_Isolate_ptr(
                Cast_Script_HeapObject_Tagged(
                    SharedFunctionInfo::script(shared.op_arrow().op_arrow().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
                (*this).isolate_,
            );
            unique_ptr_SourcePositionTable::reset(
                &raw mut line_table,
                rt::new_at(
                    Malloced::op_new(size_of::<SourcePositionTable>()) as *mut SourcePositionTable,
                    SourcePositionTable::new(),
                ),
            );
            is_shared_cross_origin =
                Script::origin_options(script.op_arrow().op_arrow().op_arrow()).IsSharedCrossOrigin();
            let is_baseline: bool =
                AbstractCode::kind(abstract_code.op_arrow().op_arrow().op_arrow()) == code_kind::BASELINE;
            let source_position_table = Handle_TrustedByteArray::new_Tagged_TrustedByteArray_Isolate_ptr(
                AbstractCode::SourcePositionTable(
                    abstract_code.op_arrow().op_arrow().op_arrow(),
                    (*this).isolate_,
                    shared.op_deref(),
                ),
                (*this).isolate_,
            );
            let mut baseline_iterator = unique_ptr_BytecodeOffsetIterator::new_5e5c();
            let _baseline_iterator = rt::guard(&raw mut baseline_iterator);
            if is_baseline {
                let bytecodes = Handle_BytecodeArray::new_Tagged_BytecodeArray_Isolate_ptr(
                    SharedFunctionInfo::GetBytecodeArray_Isolate(
                        shared.op_arrow().op_arrow().op_arrow(),
                        (*this).isolate_,
                    ),
                    (*this).isolate_,
                );
                let bytecode_offsets = Handle_TrustedByteArray::new_Tagged_TrustedByteArray_Isolate_ptr(
                    Code::bytecode_offset_table(
                        AbstractCode::GetCode(abstract_code.op_arrow().op_arrow().op_arrow()).op_arrow(),
                    ),
                    (*this).isolate_,
                );
                unique_ptr_BytecodeOffsetIterator::op_assign(
                    &raw mut baseline_iterator,
                    &mut rt::scoped(make_unique_7823(bytecode_offsets, bytecodes)).0,
                );
            }
            // Add each position to the source position table and store inlining stacks
            // for inline positions. We store almost the same information in the
            // profiler as is stored on the code object, except that we transform source
            // positions to line numbers here, because we only care about attributing
            // ticks to a given line.
            {
                let mut it = rt::room!(SourcePositionTableIterator);
                SourcePositionTableIterator::ctor_Handle_TrustedByteArray(
                    &raw mut it,
                    source_position_table,
                    SourcePositionTableIterator::kJavaScriptOnly,
                    SourcePositionTableIterator::kSkipFunctionEntry,
                );
                while !SourcePositionTableIterator::done(&raw const it) {
                    let position: i32 = SourcePositionTableIterator::source_position(&raw const it).ScriptOffset();
                    let mut inlining_id: i32 = SourcePositionTableIterator::source_position(&raw const it).InliningId();
                    let mut code_offset = SourcePositionTableIterator::code_offset(&raw const it);
                    if is_baseline {
                        // Use the bytecode offset to calculate pc offset for baseline code.
                        BytecodeOffsetIterator::AdvanceToBytecodeOffset(baseline_iterator.op_arrow(), code_offset);
                        code_offset =
                            BytecodeOffsetIterator::current_pc_start_offset(baseline_iterator.op_arrow()) as i32;
                    }
                    if inlining_id == SourcePosition::kNotInlined {
                        let mut info = Script_PositionInfo::new();
                        Script::GetPositionInfo(
                            script.op_arrow().op_arrow().op_arrow(),
                            position,
                            &raw mut info,
                            script_offset_flag::kWithOffset,
                        );
                        SourcePositionTable::SetPosition(
                            line_table.op_arrow(),
                            code_offset,
                            LineAndColumn { line: info.line.wrapping_add(1), column: info.column.wrapping_add(1) },
                            inlining_id,
                        );
                    } else {
                        let mut stack = rt::room!(vector_SourcePositionInfo);
                        SourcePosition::InliningStack(
                            &raw mut stack,
                            &SourcePositionTableIterator::source_position(&raw const it),
                            (*this).isolate_,
                            AbstractCode::GetCode(abstract_code.op_arrow().op_arrow().op_arrow()),
                        );
                        let _stack = rt::guard(&raw mut stack);
                        // When we have an inlining id and we are doing cross-script inlining,
                        // then the script of the inlined frames may be different to the script
                        // of |shared|.
                        let mut line_and_column = LineAndColumn {
                            line: (*vector_SourcePositionInfo::front(&raw mut stack)).line.wrapping_add(1),
                            column: (*vector_SourcePositionInfo::front(&raw mut stack)).column.wrapping_add(1),
                        };
                        SourcePositionTable::SetPosition(
                            line_table.op_arrow(),
                            code_offset,
                            line_and_column,
                            inlining_id,
                        );
                        let mut inline_stack = ProfileStackTrace::new();
                        let _inline_stack = rt::guard(&raw mut inline_stack);
                        for pos_info in rt::each(
                            vector_SourcePositionInfo::begin(&raw mut stack).__i_,
                            vector_SourcePositionInfo::end(&raw mut stack).__i_,
                        ) {
                            if (*pos_info).position.ScriptOffset() == kNoSourcePosition {
                                continue;
                            }
                            if (*pos_info).script.base.is_null() {
                                continue;
                            }
                            let mut script_pos_info = Script_PositionInfo::new();
                            Script::GetPositionInfo(
                                (*pos_info).script.op_arrow().op_arrow(),
                                (*pos_info).position.ScriptOffset(),
                                &raw mut script_pos_info,
                                script_offset_flag::kWithOffset,
                            );
                            line_and_column = LineAndColumn {
                                line: script_pos_info.line.wrapping_add(1),
                                column: script_pos_info.column.wrapping_add(1),
                            };
                            let resource_name: *const i8 =
                                if IsName(Script::name((*pos_info).script.op_arrow().op_arrow())) {
                                    Self::GetName_Tagged_Name(
                                        this,
                                        Cast_Name_Object_Tagged(
                                            Script::name((*pos_info).script.op_arrow().op_arrow()),
                                            SourceLocation::CurrentIfDebug(),
                                        ),
                                    )
                                } else {
                                    *CodeEntry_kEmptyResourceName.p()
                                };
                            let mut inline_is_shared_cross_origin: bool =
                                Script::origin_options((*pos_info).script.op_arrow().op_arrow()).IsSharedCrossOrigin();
                            // We need the start line number and column number of the function for
                            // kLeafNodeLineNumbers mode. Creating a SourcePositionInfo is a handy
                            // way of getting both easily.
                            let mut start_pos_info = rt::room!(SourcePositionInfo);
                            SourcePositionInfo::ctor(
                                &raw mut start_pos_info,
                                (*this).isolate_,
                                SourcePosition::new(
                                    SharedFunctionInfo::StartPosition((*pos_info).shared.op_arrow().op_arrow()),
                                    SourcePosition::kNotInlined,
                                ),
                                DirectHandle_SharedFunctionInfo::new_SharedFunctionInfo((*pos_info).shared),
                            );
                            let mut t_8: *mut rt::c_void = std::ptr::null_mut::<rt::c_void>();
                            let a_3 = Self::GetFunctionName(this, (*pos_info).shared.op_deref());
                            let a_5 = LineAndColumn {
                                line: start_pos_info.line.wrapping_add(1),
                                column: start_pos_info.column.wrapping_add(1),
                            };
                            let inline_entry: *mut CodeEntry = CodeEntryStorage::Create_CodeTag_ref_0711(
                                tag,
                                a_3,
                                resource_name,
                                a_5,
                                &raw mut t_8,
                                &raw mut inline_is_shared_cross_origin,
                            );
                            CodeEntry::FillFunctionInfo(inline_entry, (*pos_info).shared.op_deref());
                            // Create a canonical CodeEntry for each inlined frame and then reuse
                            // them for subsequent inline stacks to avoid a lot of duplication.
                            let cached_entry = GetOrInsertCachedEntry(
                                &raw mut cached_inline_entries,
                                inline_entry,
                                (*this).code_entries_,
                            );
                            ProfileStackTrace::__Cr_push_back_CodeEntryAndPosition_ref_d6199(
                                &raw mut inline_stack,
                                &mut CodeEntryAndPosition { code_entry: cached_entry, line_and_column },
                            );
                        }
                        unordered_map_i32_ProfileStackTrace::emplace_i32_ref_ProfileStackTrace(
                            &raw mut inline_stacks,
                            &raw mut inlining_id,
                            &raw mut inline_stack,
                        );
                    }
                    SourcePositionTableIterator::Advance(&raw mut it);
                }
            }
        }
        let a_10 = Self::GetFunctionName(this, shared.op_deref());
        let a_11 =
            Self::GetName_Tagged_Name(this, Self::InferScriptName(this, script_name.op_deref(), shared.op_deref()));
        let a_12 = LineAndColumn { line, column };
        (*rec).entry = CodeEntryStorage::Create_CodeTag_ref_6710(
            tag,
            a_10,
            a_11,
            a_12,
            &raw mut line_table,
            &raw mut is_shared_cross_origin,
        );
        if !unordered_map_i32_ProfileStackTrace::empty(&raw const inline_stacks) {
            {
                rt::temp!(t_15, unordered_set_CodeEntry_ptr_Hasher_Equals);
                rt::temp!(t_16, unordered_map_i32_ProfileStackTrace);
                CodeEntry::SetInlineStacks(
                    (*rec).entry,
                    {
                        unordered_set_CodeEntry_ptr_Hasher_Equals::ctor(t_15.p(), &raw mut cached_inline_entries);
                        t_15.live()
                    },
                    {
                        unordered_map_i32_ProfileStackTrace::ctor(t_16.p(), &raw mut inline_stacks);
                        t_16.live()
                    },
                );
            }
        }
        CodeEntry::FillFunctionInfo((*rec).entry, shared.op_deref());
        (*rec).instruction_size = AbstractCode::InstructionSize(abstract_code.op_arrow().op_arrow().op_arrow()) as u32;
        WeakCodeRegistry::Track((*this).weak_code_registry_, (*rec).entry, abstract_code);
        Self::DispatchCodeEvent(this, &raw const evt_rec);
    }

    pub unsafe fn CodeCreateEvent_WasmCode_ptr(
        this: *mut Self,
        tag: LogEventListener_CodeTag,
        code: *const WasmCode,
        name: Vector_const_i8,
        source_url: string_view,
        code_offset: i32,
        script_id: i32,
    ) {
        let mut evt_rec = rt::room!(CodeEventsContainer);
        CodeEventsContainer::ctor(&raw mut evt_rec, code_event_record_type::kCodeCreation);
        let rec: *mut CodeCreateEventRecord = evt_rec.CodeCreateEventRecord_();
        (*rec).instruction_start = WasmCode::instruction_start(code);
        let source_url_vec = VectorOf_const_i8(source_url.__Cr_data_const_6cc5d(), source_url.__Cr_size_const_ed89c());
        let mut t_8: *mut rt::c_void = std::ptr::null_mut::<rt::c_void>();
        let mut t_9: bool = true;
        let a_2 = Self::GetName_Vector_const_i8(this, name);
        let a_3 = Self::GetName_Vector_const_i8(this, source_url_vec);
        let a_4 = LineAndColumn { line: 1, column: code_offset.wrapping_add(1) };
        let mut t_10: CodeEntry_CodeType = code_entry_code_type::WASM;
        (*rec).entry =
            CodeEntryStorage::Create_CodeTag_ref_d0cb(tag, a_2, a_3, a_4, &raw mut t_8, &raw mut t_9, &raw mut t_10);
        CodeEntry::set_script_id((*rec).entry, script_id);
        CodeEntry::set_position((*rec).entry, code_offset);
        (*rec).instruction_size = WasmCode::instructions(code).length() as u32;
        Self::DispatchCodeEvent(this, &raw const evt_rec);
    }

    pub unsafe fn CallbackEvent(this: *mut Self, name: DirectHandle_Name, entry_point: usize) {
        let mut evt_rec = rt::room!(CodeEventsContainer);
        CodeEventsContainer::ctor(&raw mut evt_rec, code_event_record_type::kCodeCreation);
        let rec: *mut CodeCreateEventRecord = evt_rec.CodeCreateEventRecord_();
        (*rec).instruction_start = entry_point;
        (*rec).entry = CodeEntryStorage::Create_CodeTag_const_i8_ptr(
            log_event_listener_code_tag::kCallback,
            Self::GetName_Tagged_Name(this, name.op_deref()),
        );
        (*rec).instruction_size = 1;
        Self::DispatchCodeEvent(this, &raw const evt_rec);
    }

    pub unsafe fn GetterCallbackEvent(this: *mut Self, name: DirectHandle_Name, entry_point: usize) {
        let mut evt_rec = rt::room!(CodeEventsContainer);
        CodeEventsContainer::ctor(&raw mut evt_rec, code_event_record_type::kCodeCreation);
        let rec: *mut CodeCreateEventRecord = evt_rec.CodeCreateEventRecord_();
        (*rec).instruction_start = entry_point;
        (*rec).entry = CodeEntryStorage::Create_CodeTag_const_i8_ptr(
            log_event_listener_code_tag::kCallback,
            Self::GetConsName(this, c"get ".as_ptr(), name.op_deref()),
        );
        (*rec).instruction_size = 1;
        Self::DispatchCodeEvent(this, &raw const evt_rec);
    }

    pub unsafe fn SetterCallbackEvent(this: *mut Self, name: DirectHandle_Name, entry_point: usize) {
        let mut evt_rec = rt::room!(CodeEventsContainer);
        CodeEventsContainer::ctor(&raw mut evt_rec, code_event_record_type::kCodeCreation);
        let rec: *mut CodeCreateEventRecord = evt_rec.CodeCreateEventRecord_();
        (*rec).instruction_start = entry_point;
        (*rec).entry = CodeEntryStorage::Create_CodeTag_const_i8_ptr(
            log_event_listener_code_tag::kCallback,
            Self::GetConsName(this, c"set ".as_ptr(), name.op_deref()),
        );
        (*rec).instruction_size = 1;
        Self::DispatchCodeEvent(this, &raw const evt_rec);
    }

    pub unsafe fn RegExpCodeCreateEvent(
        this: *mut Self,
        code: DirectHandle_AbstractCode,
        escaped_source: DirectHandle_String_,
        flags: Flags,
    ) {
        let mut evt_rec = rt::room!(CodeEventsContainer);
        CodeEventsContainer::ctor(&raw mut evt_rec, code_event_record_type::kCodeCreation);
        let rec: *mut CodeCreateEventRecord = evt_rec.CodeCreateEventRecord_();
        (*rec).instruction_start = AbstractCode::InstructionStart(code.op_arrow().op_arrow().op_arrow());
        (*rec).entry = CodeEntryStorage::Create_CodeTag_b34d(
            log_event_listener_code_tag::kRegExp,
            Self::GetConsName(this, c"RegExp: ".as_ptr(), Tagged_Name::new_String_(escaped_source.op_deref())),
            *CodeEntry_kEmptyResourceName.p(),
            LineAndColumn { line: CpuProfileNode::kNoLineNumberInfo, column: CpuProfileNode::kNoColumnNumberInfo },
            &mut std::ptr::null_mut::<rt::c_void>(),
        );
        (*rec).instruction_size = AbstractCode::InstructionSize(code.op_arrow().op_arrow().op_arrow()) as u32;
        WeakCodeRegistry::Track((*this).weak_code_registry_, (*rec).entry, code);
        Self::DispatchCodeEvent(this, &raw const evt_rec);
    }

    pub unsafe fn CodeMoveEvent(this: *mut Self, from: Tagged_InstructionStream, to: Tagged_InstructionStream) {
        let mut evt_rec = rt::room!(CodeEventsContainer);
        CodeEventsContainer::ctor(&raw mut evt_rec, code_event_record_type::kCodeMove);
        let rec: *mut CodeMoveEventRecord = evt_rec.CodeMoveEventRecord_();
        (*rec).from_instruction_start = InstructionStream::instruction_start(from.op_arrow());
        (*rec).to_instruction_start = InstructionStream::instruction_start(to.op_arrow());
        Self::DispatchCodeEvent(this, &raw const evt_rec);
    }

    pub unsafe fn BytecodeMoveEvent(this: *mut Self, from: Tagged_BytecodeArray, to: Tagged_BytecodeArray) {
        let mut evt_rec = rt::room!(CodeEventsContainer);
        CodeEventsContainer::ctor(&raw mut evt_rec, code_event_record_type::kCodeMove);
        let rec: *mut CodeMoveEventRecord = evt_rec.CodeMoveEventRecord_();
        (*rec).from_instruction_start = BytecodeArray::GetFirstBytecodeAddress(from.op_arrow());
        (*rec).to_instruction_start = BytecodeArray::GetFirstBytecodeAddress(to.op_arrow());
        Self::DispatchCodeEvent(this, &raw const evt_rec);
    }

    pub unsafe fn NativeContextMoveEvent(this: *mut Self, from: usize, to: usize) {
        let mut evt_rec = rt::room!(CodeEventsContainer);
        CodeEventsContainer::ctor(&raw mut evt_rec, code_event_record_type::kNativeContextMove);
        (*evt_rec.NativeContextMoveEventRecord_()).from_address = from;
        (*evt_rec.NativeContextMoveEventRecord_()).to_address = to;
        Self::DispatchCodeEvent(this, &raw const evt_rec);
    }

    pub unsafe fn CodeDisableOptEvent(
        this: *mut Self,
        code: DirectHandle_AbstractCode,
        shared: DirectHandle_SharedFunctionInfo,
    ) {
        let mut evt_rec = rt::room!(CodeEventsContainer);
        CodeEventsContainer::ctor(&raw mut evt_rec, code_event_record_type::kCodeDisableOpt);
        let rec: *mut CodeDisableOptEventRecord = evt_rec.CodeDisableOptEventRecord_();
        (*rec).instruction_start = AbstractCode::InstructionStart(code.op_arrow().op_arrow().op_arrow());
        (*rec).bailout_reason =
            GetBailoutReason(SharedFunctionInfo::disabled_optimization_reason(shared.op_arrow().op_arrow().op_arrow()));
        Self::DispatchCodeEvent(this, &raw const evt_rec);
    }

    pub unsafe fn CodeDeoptEvent(
        this: *mut Self,
        code: DirectHandle_Code,
        kind: DeoptimizeKind,
        pc: usize,
        fp_to_sp_delta: i32,
    ) {
        let mut evt_rec = rt::room!(CodeEventsContainer);
        CodeEventsContainer::ctor(&raw mut evt_rec, code_event_record_type::kCodeDeopt);
        let rec: *mut CodeDeoptEventRecord = &raw mut evt_rec.CodeDeoptEventRecord_;
        let info = Deoptimizer::ComputeDeoptInfo(code.op_deref(), pc);
        (*rec).instruction_start = Code::instruction_start(code.op_arrow().op_arrow().op_arrow());
        (*rec).deopt_reason = DeoptimizeReasonToString(info.deopt_reason);
        (*rec).deopt_id = info.deopt_id;
        (*rec).pc = pc;
        (*rec).fp_to_sp_delta = fp_to_sp_delta;
        // When a function is deoptimized, we store the deoptimized frame information
        // for the use of GetDeoptInfos().
        Self::AttachDeoptInlinedFrames(this, code, rec);
        Self::DispatchCodeEvent(this, &raw const evt_rec);
    }

    pub unsafe fn WeakCodeClearEvent(this: *mut Self) {
        WeakCodeRegistry::Sweep((*this).weak_code_registry_, &raw mut (*this).base_Listener);
    }

    pub unsafe fn OnHeapObjectDeletion(this: *mut Self, entry: *mut CodeEntry) {
        let mut evt_rec = rt::room!(CodeEventsContainer);
        CodeEventsContainer::ctor(&raw mut evt_rec, code_event_record_type::kCodeDelete);
        (*evt_rec.CodeDeleteEventRecord_()).entry = entry;
        Self::DispatchCodeEvent(this, &raw const evt_rec);
    }

    pub unsafe fn CodeSweepEvent(this: *mut Self) {
        WeakCodeRegistry::Sweep((*this).weak_code_registry_, &raw mut (*this).base_Listener);
    }

    pub unsafe fn GetName_Vector_const_i8(this: *mut Self, name: Vector_const_i8) -> *const i8 {
        // TODO(all): Change {StringsStorage} to accept non-null-terminated strings.
        let mut null_terminated = rt::room!(UniqueArray_i8);
        UniqueArray_i8::New(&raw mut null_terminated, name.size().wrapping_add(1));
        let _null_terminated = rt::guard(&raw mut null_terminated);
        copy_const_i8_ptr_i8_ptr(name.begin(), name.end(), UniqueArray_i8::begin(&raw const null_terminated));
        *UniqueArray_i8::op_index(&raw const null_terminated, name.size()) = 0;
        Self::GetName(this, UniqueArray_i8::begin(&raw const null_terminated))
    }

    pub unsafe fn InferScriptName(this: *mut Self, name: Tagged_Name, info: Tagged_SharedFunctionInfo) -> Tagged_Name {
        if IsString_Tagged_HeapObject(name.base)
            && String_::length(Cast_String__Name_Tagged(name, SourceLocation::CurrentIfDebug()).op_arrow()) != 0
        {
            return name;
        }
        if !IsScript_Tagged_HeapObject(SharedFunctionInfo::script(info.op_arrow())) {
            return name;
        }
        let source_url = Tagged_Object::new_TaggedImpl_1_usize(
            Script::source_url(
                Cast_Script_HeapObject_Tagged(
                    SharedFunctionInfo::script(info.op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            )
            .base
            .base,
        );
        if IsName(source_url) { Cast_Name_Object_Tagged(source_url, SourceLocation::CurrentIfDebug()) } else { name }
    }

    pub unsafe fn GetFunctionName(this: *mut Self, shared: Tagged_SharedFunctionInfo) -> *const i8 {
        match (*this).naming_mode_ {
            kDebugNaming => {
                Self::GetName(this, rt::scoped(SharedFunctionInfo::DebugNameCStr(shared.op_arrow())).0.get())
            }
            kStandardNaming => {
                Self::GetName_Tagged_Name(this, Tagged_Name::new_String_(SharedFunctionInfo::Name(shared.op_arrow())))
            }
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }

    pub unsafe fn AttachDeoptInlinedFrames(this: *mut Self, code: DirectHandle_Code, rec: *mut CodeDeoptEventRecord) {
        let deopt_id = (*rec).deopt_id;
        let mut last_position = SourcePosition::Unknown();
        let mask: i32 = RelocInfo::ModeMask(RelocInfo::DEOPT_ID)
            | RelocInfo::ModeMask(RelocInfo::DEOPT_SCRIPT_OFFSET)
            | RelocInfo::ModeMask(RelocInfo::DEOPT_INLINING_ID);
        (*rec).deopt_frames = std::ptr::null_mut::<CpuProfileDeoptFrame>();
        (*rec).deopt_frame_count = 0;
        {
            let mut it = rt::room!(RelocIterator);
            RelocIterator::ctor_Tagged_Code(&raw mut it, code.op_deref(), mask);
            'outer: while !RelocIteratorBase_RelocInfo::done(&raw const it.base) {
                'next: {
                    let info = RelocIteratorBase_RelocInfo::rinfo(&raw mut it.base);
                    if RelocInfo::rmode(info) == RelocInfo::DEOPT_SCRIPT_OFFSET {
                        let script_offset = RelocInfo::data(info) as i32;
                        RelocIteratorBase_RelocInfo::next(&raw mut it.base);
                        let inlining_id = RelocInfo::data(RelocIteratorBase_RelocInfo::rinfo(&raw mut it.base)) as i32;
                        last_position = SourcePosition::new(script_offset, inlining_id);
                        break 'next;
                    }
                    if RelocInfo::rmode(info) == RelocInfo::DEOPT_ID {
                        if deopt_id != RelocInfo::data(info) as i32 {
                            break 'next;
                        }
                        if !last_position.IsKnown() {
                            break 'next;
                        }
                        // SourcePosition::InliningStack allocates a handle for the SFI of each
                        // frame. These don't escape this function, but quickly add up. This
                        // scope limits their lifetime.
                        let _scope = rt::scoped(HandleScope::new((*this).isolate_));
                        let mut stack = rt::room!(vector_SourcePositionInfo);
                        SourcePosition::InliningStack(
                            &raw mut stack,
                            &raw const last_position,
                            (*this).isolate_,
                            code.op_deref(),
                        );
                        let _stack = rt::guard(&raw mut stack);
                        let n_1 = vector_SourcePositionInfo::size(&raw const stack);
                        let deopt_frames: *mut CpuProfileDeoptFrame =
                            rt::operator_new(rt::array_size::<CpuProfileDeoptFrame>(n_1, 0))
                                as *mut CpuProfileDeoptFrame;
                        let mut deopt_frame_count: i32 = 0;
                        for pos_info in rt::each(
                            vector_SourcePositionInfo::begin(&raw mut stack).__i_,
                            vector_SourcePositionInfo::end(&raw mut stack).__i_,
                        ) {
                            if (*pos_info).position.ScriptOffset() == kNoSourcePosition {
                                continue;
                            }
                            if (*pos_info).script.base.is_null() {
                                continue;
                            }
                            let script_id = Script::id((*pos_info).script.op_arrow().op_arrow());
                            let offset = (*pos_info).position.ScriptOffset() as usize;
                            *deopt_frames.offset(deopt_frame_count as isize) =
                                CpuProfileDeoptFrame { script_id, position: offset };
                            deopt_frame_count = deopt_frame_count.wrapping_add(1);
                        }
                        (*rec).deopt_frames = deopt_frames;
                        (*rec).deopt_frame_count = deopt_frame_count;
                        break 'outer;
                    }
                }
                RelocIteratorBase_RelocInfo::next(&raw mut it.base);
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeEventObserver_vtable {
    pub CodeEventHandler: unsafe fn(*mut CodeEventObserver, *const CodeEventsContainer),
    pub destroy: unsafe fn(*mut CodeEventObserver),
    pub delete: unsafe fn(*mut CodeEventObserver),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeEventObserver {
    pub vptr: *const rt::Table,
}

pub static CodeEventObserver_VTABLE: rt::Const<(rt::VTable<CodeEventObserver_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CodeEventObserver_vtable {
            CodeEventHandler: |p0, p1| rt::pure_virtual(),
            destroy: CodeEventObserver::dtor,
            delete: |p0| unsafe {
                CodeEventObserver::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl CodeEventObserver {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const CodeEventObserver_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfilerListener {
    pub base_LogEventListener: LogEventListener,
    pub base_Listener: WeakCodeRegistry_Listener,
    pub isolate_: *mut Isolate,
    pub observer_: *mut CodeEventObserver,
    pub code_entries_: *mut CodeEntryStorage,
    pub weak_code_registry_: *mut WeakCodeRegistry,
    pub naming_mode_: CpuProfilingNamingMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfilerListener_vtable {
    pub destroy: unsafe fn(*mut ProfilerListener),
    pub delete: unsafe fn(*mut ProfilerListener),
    pub CodeCreateEvent: unsafe fn(*mut ProfilerListener, LogEventListener_CodeTag, usize, *const i8),
    pub CodeCreateEvent_2: unsafe fn(*mut ProfilerListener, LogEventListener_CodeTag, usize, usize),
    pub CodeCreateEvent_3: unsafe fn(*mut ProfilerListener, LogEventListener_CodeTag, usize, usize, usize),
    pub CodeCreateEvent_4: unsafe fn(*mut ProfilerListener, LogEventListener_CodeTag, usize, usize, usize, i32, i32),
    pub CodeCreateEvent_5: unsafe fn(
        *mut ProfilerListener,
        LogEventListener_CodeTag,
        *const WasmCode,
        Vector_const_i8,
        string_view,
        i32,
        i32,
    ),
    pub CallbackEvent: unsafe fn(*mut ProfilerListener, usize, usize),
    pub GetterCallbackEvent: unsafe fn(*mut ProfilerListener, usize, usize),
    pub SetterCallbackEvent: unsafe fn(*mut ProfilerListener, usize, usize),
    pub RegExpCodeCreateEvent: unsafe fn(*mut ProfilerListener, usize, usize, u32),
    pub CodeMoveEvent: unsafe fn(*mut ProfilerListener, usize, usize),
    pub BytecodeMoveEvent: unsafe fn(*mut ProfilerListener, usize, usize),
    pub SharedFunctionInfoMoveEvent: unsafe fn(*mut ProfilerListener, usize, usize),
    pub NativeContextMoveEvent: unsafe fn(*mut ProfilerListener, usize, usize),
    pub CodeMovingGCEvent: unsafe fn(*mut ProfilerListener),
    pub CodeDisableOptEvent: unsafe fn(*mut ProfilerListener, usize, usize),
    pub CodeDeoptEvent: unsafe fn(*mut ProfilerListener, usize, DeoptimizeKind, usize, i32),
    pub CodeDependencyChangeEvent: unsafe fn(*mut ProfilerListener, usize, usize, *const i8),
    pub WeakCodeClearEvent: unsafe fn(*mut ProfilerListener),
    pub is_listening_to_code_events: unsafe fn(*mut ProfilerListener) -> bool,
    pub allows_code_compaction: unsafe fn(*mut ProfilerListener) -> bool,
    pub OnHeapObjectDeletion: unsafe fn(*mut ProfilerListener, *mut CodeEntry),
}

impl rt::Destroy for ProfilerListener {
    #[inline(always)]
    unsafe fn destroy(this: *mut ProfilerListener) { ProfilerListener::dtor(this) }
}

pub static ProfilerListener_VTABLE: rt::Const<(
    rt::VTable<ProfilerListener_vtable>,
    rt::VTable<WeakCodeRegistry_Listener_vtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ProfilerListener_vtable {
            destroy: ProfilerListener::dtor,
            delete: |p0| unsafe {
                ProfilerListener::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            CodeCreateEvent: |p0, p1, p2, p3| unsafe {
                ProfilerListener::CodeCreateEvent(p0, p1, rt::same_bytes(p2), p3)
            },
            CodeCreateEvent_2: |p0, p1, p2, p3| unsafe {
                ProfilerListener::CodeCreateEvent_DirectHandle_Name(p0, p1, rt::same_bytes(p2), rt::same_bytes(p3))
            },
            CodeCreateEvent_3: |p0, p1, p2, p3, p4| unsafe {
                ProfilerListener::internal_CodeCreateEvent_CodeTag_DirectHandle_AbstractCode_DirectHandle__7ce72(
                    p0,
                    p1,
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            CodeCreateEvent_4: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                ProfilerListener::internal_CodeCreateEvent_CodeTag_DirectHandle_AbstractCode_DirectHandle__2050d(
                    p0,
                    p1,
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                    p5,
                    p6,
                )
            },
            CodeCreateEvent_5: ProfilerListener::CodeCreateEvent_WasmCode_ptr,
            CallbackEvent: |p0, p1, p2| unsafe { ProfilerListener::CallbackEvent(p0, rt::same_bytes(p1), p2) },
            GetterCallbackEvent: |p0, p1, p2| unsafe {
                ProfilerListener::GetterCallbackEvent(p0, rt::same_bytes(p1), p2)
            },
            SetterCallbackEvent: |p0, p1, p2| unsafe {
                ProfilerListener::SetterCallbackEvent(p0, rt::same_bytes(p1), p2)
            },
            RegExpCodeCreateEvent: |p0, p1, p2, p3| unsafe {
                ProfilerListener::RegExpCodeCreateEvent(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
            },
            CodeMoveEvent: |p0, p1, p2| unsafe {
                ProfilerListener::CodeMoveEvent(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            BytecodeMoveEvent: |p0, p1, p2| unsafe {
                ProfilerListener::BytecodeMoveEvent(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            SharedFunctionInfoMoveEvent: ProfilerListener::SharedFunctionInfoMoveEvent,
            NativeContextMoveEvent: ProfilerListener::NativeContextMoveEvent,
            CodeMovingGCEvent: ProfilerListener::CodeMovingGCEvent,
            CodeDisableOptEvent: |p0, p1, p2| unsafe {
                ProfilerListener::CodeDisableOptEvent(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            CodeDeoptEvent: |p0, p1, p2, p3, p4| unsafe {
                ProfilerListener::CodeDeoptEvent(p0, rt::same_bytes(p1), p2, p3, p4)
            },
            CodeDependencyChangeEvent: |p0, p1, p2, p3| unsafe {
                ProfilerListener::CodeDependencyChangeEvent(p0, rt::same_bytes(p1), rt::same_bytes(p2), p3)
            },
            WeakCodeClearEvent: ProfilerListener::WeakCodeClearEvent,
            is_listening_to_code_events: |p0| unsafe {
                LogEventListener::is_listening_to_code_events(p0 as *mut LogEventListener)
            },
            allows_code_compaction: |p0| unsafe {
                LogEventListener::allows_code_compaction(p0 as *mut LogEventListener)
            },
            OnHeapObjectDeletion: ProfilerListener::OnHeapObjectDeletion,
        },
    },
    rt::VTable {
        offset_to_top: -8,
        type_info: std::ptr::null(),
        slots: WeakCodeRegistry_Listener_vtable {
            OnHeapObjectDeletion: |p0, p1| unsafe {
                ProfilerListener::OnHeapObjectDeletion((p0 as *mut u8).sub(8) as *mut ProfilerListener, p1)
            },
        },
    },
));

impl ProfilerListener {
    #[inline]
    pub unsafe fn SharedFunctionInfoMoveEvent(this: *mut Self, from: usize, to: usize) {}

    #[inline]
    pub unsafe fn CodeMovingGCEvent(this: *mut Self) {}

    #[inline]
    pub unsafe fn CodeDependencyChangeEvent(
        this: *mut Self,
        code: Tagged_Code,
        sfi: Tagged_SharedFunctionInfo,
        reason: *const i8,
    ) {
    }

    #[inline]
    pub unsafe fn GetName_Tagged_Name(this: *mut Self, name: Tagged_Name) -> *const i8 {
        StringsStorage::GetName_Tagged_Name(CodeEntryStorage::strings((*this).code_entries_), name)
    }

    #[inline]
    pub unsafe fn GetName(this: *mut Self, name: *const i8) -> *const i8 {
        StringsStorage::GetCopy(CodeEntryStorage::strings((*this).code_entries_), name)
    }

    #[inline]
    pub unsafe fn GetConsName(this: *mut Self, prefix: *const i8, name: Tagged_Name) -> *const i8 {
        StringsStorage::GetConsName(CodeEntryStorage::strings((*this).code_entries_), prefix, name)
    }

    #[inline(always)]
    pub unsafe fn DispatchCodeEvent(this: *mut Self, evt_rec: *const CodeEventsContainer) {
        ((**((*this).observer_ as *const *const CodeEventObserver_vtable)).CodeEventHandler)(
            (*this).observer_,
            evt_rec,
        );
    }
}
