// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/profiler/profiler-listener.cc, src/profiler/profiler-listener.h

use crate::include::v8_profiler::{CpuProfileDeoptFrame, CpuProfileNode, CpuProfilingNamingMode};
use crate::lib::algorithm::copy_3;
use crate::lib::hash_table::ne_hash_const_iterator;
use crate::lib::memory::{Delete, UniquePtrArray_2, allocator, default_delete, unique_ptr};
use crate::lib::string_view::string_view;
use crate::lib::unordered_map::UnorderedMapProfileStackTrace;
use crate::lib::unordered_set::UnorderedSetCodeEntryEquals;
use crate::lib::vector::{ProfileStackTrace, vector};
use crate::src::base::flags::Flags;
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::{ConstVector, vector_of_with_size};
use crate::src::baseline::bytecode_offset_iterator::BytecodeOffsetIterator;
use crate::src::codegen::bailout_reason::get_bailout_reason;
use crate::src::codegen::reloc_info::{RelocInfo, RelocInfoMode, RelocIterator, RelocIteratorBase};
use crate::src::codegen::source_position::{SourcePosition, SourcePositionInfo};
use crate::src::codegen::source_position_table::{FunctionEntryFilter, IterationFilter, SourcePositionTableIterator};
use crate::src::common::globals::{DeoptimizeKind, NO_SOURCE_POSITION};
use crate::src::copies::lib::memory::make_unique_bytecode_offset_iterator;
use crate::src::deoptimizer::deoptimize_reason::deoptimize_reason_to_string;
use crate::src::deoptimizer::deoptimizer::Deoptimizer;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::logging::code_events::{CodeTag, LogEventListener};
use crate::src::objects::abstract_code::AbstractCode;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::cast;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::fixed_primitive_array::TrustedByteArray;
use crate::src::objects::heap_object::{HeapObject, is_name, is_script_heap_object, is_string_heap_object};
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::name::Name;
use crate::src::objects::objects::Object;
use crate::src::objects::script::{OffsetFlag, Script, ScriptPositionInfo};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject};
use crate::src::profiler::cpu_profiler::{
    CodeCreateEventRecord, CodeDeoptEventRecord, CodeDisableOptEventRecord, CodeEventRecordType, CodeEventsContainer,
    CodeMoveEventRecord,
};
use crate::src::profiler::profile_generator::{
    CodeEntry, CodeEntryAndPosition, CodeEntryCodeType, CodeEntryStorage, EMPTY_RESOURCE_NAME, LineAndColumn,
    SourcePositionTable,
};
use crate::src::profiler::strings_storage::StringsStorage;
use crate::src::profiler::weak_code_registry::{WeakCodeRegistry, WeakCodeRegistryListener, WeakCodeRegistryListenerVtable};
use crate::src::utils::allocation::Malloced;
use crate::src::wasm::wasm_code_manager::WasmCode;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeEventObserver {
    pub vptr: *const rt::Table,
}

impl CodeEventObserver {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: rt::table!(CODE_EVENT_OBSERVER_VTABLE) } }

    #[inline(always)]
    pub unsafe fn code_event_handler(this: *mut Self, evt_rec: *const CodeEventsContainer) {
        ((**(this as *const *const CodeEventObserverVtable)).code_event_handler)(this, evt_rec)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeEventObserverVtable {
    pub code_event_handler: unsafe fn(*mut CodeEventObserver, *const CodeEventsContainer),
    pub destroy: unsafe fn(*mut CodeEventObserver),
    pub delete: unsafe fn(*mut CodeEventObserver),
}

pub static CODE_EVENT_OBSERVER_VTABLE: rt::Const<(rt::VTable<CodeEventObserverVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CodeEventObserverVtable {
            code_event_handler: |p0, p1| rt::pure_virtual(),
            destroy: CodeEventObserver::destroy,
            delete: |p0| unsafe {
                CodeEventObserver::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfilerListener {
    pub base_log_event_listener: LogEventListener,
    pub base_listener: WeakCodeRegistryListener,
    pub isolate: *mut Isolate,
    pub observer: *mut CodeEventObserver,
    pub code_entries: *mut CodeEntryStorage,
    pub weak_code_registry: *mut WeakCodeRegistry,
    pub naming_mode: CpuProfilingNamingMode,
}

impl ProfilerListener {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const ProfilerListenerVtable)).delete)(this) }

    #[inline]
    pub unsafe fn shared_function_info_move_event(this: *mut Self, from: usize, to: usize) {}

    #[inline]
    pub unsafe fn code_moving_gc_event(this: *mut Self) {}

    #[inline]
    pub unsafe fn code_dependency_change_event(
        this: *mut Self,
        code: Tagged<Code>,
        sfi: Tagged<SharedFunctionInfo>,
        reason: *const i8,
    ) {
    }

    #[inline]
    pub unsafe fn get_name(this: *mut Self, name: Tagged<Name>) -> *const i8 {
        StringsStorage::get_name(CodeEntryStorage::strings((*this).code_entries), name)
    }

    #[inline]
    pub unsafe fn get_name_str(this: *mut Self, name: *const i8) -> *const i8 {
        StringsStorage::get_copy(CodeEntryStorage::strings((*this).code_entries), name)
    }

    #[inline]
    pub unsafe fn get_cons_name(this: *mut Self, prefix: *const i8, name: Tagged<Name>) -> *const i8 {
        StringsStorage::get_cons_name(CodeEntryStorage::strings((*this).code_entries), prefix, name)
    }

    #[inline(always)]
    pub unsafe fn dispatch_code_event(this: *mut Self, evt_rec: *const CodeEventsContainer) {
        CodeEventObserver::code_event_handler((*this).observer, evt_rec);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfilerListenerVtable {
    pub destroy: unsafe fn(*mut ProfilerListener),
    pub delete: unsafe fn(*mut ProfilerListener),
    pub code_create_event: unsafe fn(*mut ProfilerListener, u8, usize, *const i8),
    pub code_create_event_2: unsafe fn(*mut ProfilerListener, u8, usize, usize),
    pub code_create_event_3: unsafe fn(*mut ProfilerListener, u8, usize, usize, usize),
    pub code_create_event_4: unsafe fn(*mut ProfilerListener, u8, usize, usize, usize, i32, i32),
    pub code_create_event_5:
        unsafe fn(*mut ProfilerListener, u8, *const WasmCode, ConstVector<i8>, string_view, i32, i32),
    pub callback_event: unsafe fn(*mut ProfilerListener, usize, usize),
    pub getter_callback_event: unsafe fn(*mut ProfilerListener, usize, usize),
    pub setter_callback_event: unsafe fn(*mut ProfilerListener, usize, usize),
    pub regexp_code_create_event: unsafe fn(*mut ProfilerListener, usize, usize, u32),
    pub code_move_event: unsafe fn(*mut ProfilerListener, usize, usize),
    pub bytecode_move_event: unsafe fn(*mut ProfilerListener, usize, usize),
    pub shared_function_info_move_event: unsafe fn(*mut ProfilerListener, usize, usize),
    pub native_context_move_event: unsafe fn(*mut ProfilerListener, usize, usize),
    pub code_moving_gc_event: unsafe fn(*mut ProfilerListener),
    pub code_disable_opt_event: unsafe fn(*mut ProfilerListener, usize, usize),
    pub code_deopt_event: unsafe fn(*mut ProfilerListener, usize, u8, usize, i32),
    pub code_dependency_change_event: unsafe fn(*mut ProfilerListener, usize, usize, *const i8),
    pub weak_code_clear_event: unsafe fn(*mut ProfilerListener),
    pub is_listening_to_code_events: unsafe fn(*mut ProfilerListener) -> bool,
    pub allows_code_compaction: unsafe fn(*mut ProfilerListener) -> bool,
    pub on_heap_object_deletion: unsafe fn(*mut ProfilerListener, *mut CodeEntry),
}

impl rt::Destroy for ProfilerListener {
    #[inline(always)]
    unsafe fn destroy(this: *mut ProfilerListener) { ProfilerListener::destroy(this) }
}

pub static PROFILER_LISTENER_VTABLE: rt::Const<(
    rt::VTable<ProfilerListenerVtable>,
    rt::VTable<WeakCodeRegistryListenerVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ProfilerListenerVtable {
            destroy: ProfilerListener::destroy,
            delete: |p0| unsafe {
                ProfilerListener::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            code_create_event: |p0, p1, p2, p3| unsafe {
                ProfilerListener::code_create_event(p0, CodeTag::from_raw(p1), rt::same_bytes(p2), p3)
            },
            code_create_event_2: |p0, p1, p2, p3| unsafe {
                ProfilerListener::code_create_event_name(
                    p0,
                    CodeTag::from_raw(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            code_create_event_3: |p0, p1, p2, p3, p4| unsafe {
                ProfilerListener::code_create_event_shared_function_info(
                    p0,
                    CodeTag::from_raw(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            code_create_event_4: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                ProfilerListener::code_create_event_shared_function_info_with_line(
                    p0,
                    CodeTag::from_raw(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                    p5,
                    p6,
                )
            },
            code_create_event_5: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                ProfilerListener::code_create_event_wasm_code(p0, CodeTag::from_raw(p1), p2, p3, p4, p5, p6)
            },
            callback_event: |p0, p1, p2| unsafe { ProfilerListener::callback_event(p0, rt::same_bytes(p1), p2) },
            getter_callback_event: |p0, p1, p2| unsafe {
                ProfilerListener::getter_callback_event(p0, rt::same_bytes(p1), p2)
            },
            setter_callback_event: |p0, p1, p2| unsafe {
                ProfilerListener::setter_callback_event(p0, rt::same_bytes(p1), p2)
            },
            regexp_code_create_event: |p0, p1, p2, p3| unsafe {
                ProfilerListener::regexp_code_create_event(
                    p0,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            code_move_event: |p0, p1, p2| unsafe {
                ProfilerListener::code_move_event(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            bytecode_move_event: |p0, p1, p2| unsafe {
                ProfilerListener::bytecode_move_event(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            shared_function_info_move_event: ProfilerListener::shared_function_info_move_event,
            native_context_move_event: ProfilerListener::native_context_move_event,
            code_moving_gc_event: ProfilerListener::code_moving_gc_event,
            code_disable_opt_event: |p0, p1, p2| unsafe {
                ProfilerListener::code_disable_opt_event(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            code_deopt_event: |p0, p1, p2, p3, p4| unsafe {
                ProfilerListener::code_deopt_event(p0, rt::same_bytes(p1), DeoptimizeKind::from_raw(p2), p3, p4)
            },
            code_dependency_change_event: |p0, p1, p2, p3| unsafe {
                ProfilerListener::code_dependency_change_event(p0, rt::same_bytes(p1), rt::same_bytes(p2), p3)
            },
            weak_code_clear_event: ProfilerListener::weak_code_clear_event,
            is_listening_to_code_events: |p0| unsafe {
                LogEventListener::is_listening_to_code_events(p0 as *mut LogEventListener)
            },
            allows_code_compaction: |p0| unsafe {
                LogEventListener::allows_code_compaction(p0 as *mut LogEventListener)
            },
            on_heap_object_deletion: ProfilerListener::on_heap_object_deletion,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(ProfilerListener, base_listener) as isize),
        type_info: std::ptr::null(),
        slots: WeakCodeRegistryListenerVtable {
            on_heap_object_deletion: |p0, p1| unsafe {
                ProfilerListener::on_heap_object_deletion(
                    (p0 as *mut u8).sub(offset_of!(ProfilerListener, base_listener)) as *mut ProfilerListener,
                    p1,
                )
            },
        },
    },
));

rt::forward!(ProfilerListener as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl ProfilerListener {
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        observer: *mut CodeEventObserver,
        code_entry_storage: *mut CodeEntryStorage,
        weak_code_registry: *mut WeakCodeRegistry,
        naming_mode: CpuProfilingNamingMode,
    ) {
        *(this as *mut LogEventListener) = LogEventListener::new();
        (*this).base_listener = WeakCodeRegistryListener::new();
        (*this).base_log_event_listener.vptr = rt::table!(PROFILER_LISTENER_VTABLE);
        (*this).base_listener.vptr = rt::table!(PROFILER_LISTENER_VTABLE, 1);
        (*this).isolate = isolate;
        (*this).observer = observer;
        (*this).code_entries = code_entry_storage;
        (*this).weak_code_registry = weak_code_registry;
        (*this).naming_mode = naming_mode;
    }

    pub unsafe fn destroy(this: *mut Self) {
        (*this).base_log_event_listener.vptr = rt::table!(PROFILER_LISTENER_VTABLE);
        (*this).base_listener.vptr = rt::table!(PROFILER_LISTENER_VTABLE, 1);
        LogEventListener::destroy(this as *mut LogEventListener);
    }

    pub unsafe fn code_create_event(this: *mut Self, tag: CodeTag, code: DirectHandle<AbstractCode>, name: *const i8) {
        rt::local!(evt_rec = CodeEventsContainer::construct(CodeEventRecordType::CodeCreation));
        let rec: *mut CodeCreateEventRecord = (*evt_rec).code_create_event_record();
        (*rec).instruction_start = AbstractCode::instruction_start(code.arrow().arrow().arrow());
        let mut t: *mut rt::c_void = std::ptr::null_mut::<rt::c_void>();
        let a = Self::get_name_str(this, name);
        let a_2 =
            LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO };
        (*rec).entry = CodeEntryStorage::create_2(tag, a, *EMPTY_RESOURCE_NAME.p(), a_2, &raw mut t);
        (*rec).instruction_size = AbstractCode::instruction_size(code.arrow().arrow().arrow()) as u32;
        WeakCodeRegistry::track((*this).weak_code_registry, (*rec).entry, code);
        Self::dispatch_code_event(this, evt_rec);
    }

    pub unsafe fn code_create_event_name(
        this: *mut Self,
        tag: CodeTag,
        code: DirectHandle<AbstractCode>,
        name: DirectHandle<Name>,
    ) {
        rt::local!(evt_rec = CodeEventsContainer::construct(CodeEventRecordType::CodeCreation));
        let rec: *mut CodeCreateEventRecord = (*evt_rec).code_create_event_record();
        (*rec).instruction_start = AbstractCode::instruction_start(code.arrow().arrow().arrow());
        let mut t: *mut rt::c_void = std::ptr::null_mut::<rt::c_void>();
        let a = Self::get_name(this, name.deref());
        let a_2 =
            LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO };
        (*rec).entry = CodeEntryStorage::create_2(tag, a, *EMPTY_RESOURCE_NAME.p(), a_2, &raw mut t);
        (*rec).instruction_size = AbstractCode::instruction_size(code.arrow().arrow().arrow()) as u32;
        WeakCodeRegistry::track((*this).weak_code_registry, (*rec).entry, code);
        Self::dispatch_code_event(this, evt_rec);
    }

    pub unsafe fn code_create_event_shared_function_info(
        this: *mut Self,
        tag: CodeTag,
        code: DirectHandle<AbstractCode>,
        shared: DirectHandle<SharedFunctionInfo>,
        script_name: DirectHandle<Name>,
    ) {
        rt::local!(evt_rec = CodeEventsContainer::construct(CodeEventRecordType::CodeCreation));
        let rec: *mut CodeCreateEventRecord = (*evt_rec).code_create_event_record();
        (*rec).instruction_start = AbstractCode::instruction_start(code.arrow().arrow().arrow());
        {
            rt::temp!(t, UniquePtrArray_2<[i8; 0], *mut i8>);
            let mut t_2: *mut rt::c_void = std::ptr::null_mut::<rt::c_void>();
            *t.p() = SharedFunctionInfo::debug_name_c_str(shared.arrow().arrow().arrow());
            let a = Self::get_name_str(this, (*t.live()).get());
            let a_2 = Self::get_name(this, Self::infer_script_name(this, script_name.deref(), shared.deref()));
            let a_3 = LineAndColumn {
                line: CpuProfileNode::NO_LINE_NUMBER_INFO,
                column: CpuProfileNode::NO_COLUMN_NUMBER_INFO,
            };
            (*rec).entry = CodeEntryStorage::create_2(tag, a, a_2, a_3, &raw mut t_2);
        }
        CodeEntry::fill_function_info((*rec).entry, shared.deref());
        (*rec).instruction_size = AbstractCode::instruction_size(code.arrow().arrow().arrow()) as u32;
        WeakCodeRegistry::track((*this).weak_code_registry, (*rec).entry, code);
        Self::dispatch_code_event(this, evt_rec);
    }
}

pub unsafe fn get_or_insert_cached_entry(
    entries: *mut UnorderedSetCodeEntryEquals,
    search_value: *mut CodeEntry,
    storage: *mut CodeEntryStorage,
) -> *mut CodeEntry {
    let it = UnorderedSetCodeEntryEquals::find_mut(entries, &raw const search_value);
    if ne_hash_const_iterator::<*mut CodeEntry, *mut CodeEntry>(it, UnorderedSetCodeEntryEquals::end_mut(entries)) {
        CodeEntryStorage::dec_ref(storage, search_value);
        return *it.deref();
    }
    UnorderedSetCodeEntryEquals::insert_copy(entries, &raw const search_value);
    search_value
}

impl ProfilerListener {
    pub unsafe fn code_create_event_shared_function_info_with_line(
        this: *mut Self,
        tag: CodeTag,
        abstract_code: DirectHandle<AbstractCode>,
        shared: DirectHandle<SharedFunctionInfo>,
        script_name: DirectHandle<Name>,
        line: i32,
        column: i32,
    ) {
        rt::local!(evt_rec = CodeEventsContainer::construct(CodeEventRecordType::CodeCreation));
        let rec: *mut CodeCreateEventRecord = (*evt_rec).code_create_event_record();
        (*rec).instruction_start = AbstractCode::instruction_start(abstract_code.arrow().arrow().arrow());
        rt::scoped!(unique_ptr<SourcePositionTable, default_delete<SourcePositionTable>>, line_table = unique_ptr::<SourcePositionTable, default_delete<SourcePositionTable>>::new());
        rt::scoped!(UnorderedMapProfileStackTrace, inline_stacks = UnorderedMapProfileStackTrace::new());
        rt::scoped!(UnorderedSetCodeEntryEquals, cached_inline_entries = UnorderedSetCodeEntryEquals::new());
        let mut is_shared_cross_origin = false;
        if is_script_heap_object(SharedFunctionInfo::script(shared.arrow().arrow().arrow())) {
            let script = DirectHandle::<Script>::with_object(
                cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject>(SharedFunctionInfo::script(
                    shared.arrow().arrow().arrow(),
                )),
                (*this).isolate,
            );
            unique_ptr::<SourcePositionTable, default_delete<SourcePositionTable>>::reset_ptr_3::<Malloced>(
                &raw mut line_table,
                rt::new_at(
                    Malloced::operator_new(size_of::<SourcePositionTable>()) as *mut SourcePositionTable,
                    SourcePositionTable::new(),
                ),
            );
            is_shared_cross_origin = Script::origin_options(script.arrow().arrow().arrow()).is_shared_cross_origin();
            let is_baseline = matches!(AbstractCode::kind(abstract_code.arrow().arrow().arrow()), CodeKind::BASELINE);
            let source_position_table = Handle::<TrustedByteArray>::with_object(
                AbstractCode::source_position_table(
                    abstract_code.arrow().arrow().arrow(),
                    (*this).isolate,
                    shared.deref(),
                ),
                (*this).isolate,
            );
            rt::scoped!(unique_ptr<BytecodeOffsetIterator, default_delete<BytecodeOffsetIterator>>, baseline_iterator = unique_ptr::<BytecodeOffsetIterator, default_delete<BytecodeOffsetIterator>>::new());
            if is_baseline {
                let bytecodes = Handle::<BytecodeArray>::with_object(
                    SharedFunctionInfo::get_bytecode_array_isolate(shared.arrow().arrow().arrow(), (*this).isolate),
                    (*this).isolate,
                );
                let bytecode_offsets = Handle::<TrustedByteArray>::with_object(
                    Code::bytecode_offset_table(AbstractCode::get_code(abstract_code.arrow().arrow().arrow()).arrow()),
                    (*this).isolate,
                );
                unique_ptr::<BytecodeOffsetIterator, default_delete<BytecodeOffsetIterator>>::assign_move_unique_ptr(
                    &raw mut baseline_iterator,
                    &mut rt::scoped(make_unique_bytecode_offset_iterator(bytecode_offsets, bytecodes)).0,
                );
            }
            // Add each position to the source position table and store inlining stacks
            // for inline positions. We store almost the same information in the
            // profiler as is stored on the code object, except that we transform source
            // positions to line numbers here, because we only care about attributing
            // ticks to a given line.
            {
                rt::local!(
                    it = SourcePositionTableIterator::construct_handle(
                        source_position_table,
                        IterationFilter::JavaScriptOnly,
                        FunctionEntryFilter::SkipFunctionEntry
                    )
                );
                while !SourcePositionTableIterator::done(it) {
                    let position = SourcePositionTableIterator::source_position(it).script_offset();
                    let mut inlining_id = SourcePositionTableIterator::source_position(it).inlining_id();
                    let mut code_offset = SourcePositionTableIterator::code_offset(it);
                    if is_baseline {
                        // Use the bytecode offset to calculate pc offset for baseline code.
                        BytecodeOffsetIterator::advance_to_bytecode_offset(baseline_iterator.arrow(), code_offset);
                        code_offset = BytecodeOffsetIterator::current_pc_start_offset(baseline_iterator.arrow()) as i32;
                    }
                    if inlining_id == SourcePosition::NOT_INLINED {
                        let mut info = ScriptPositionInfo::new();
                        Script::get_position_info(
                            script.arrow().arrow().arrow(),
                            position,
                            &raw mut info,
                            OffsetFlag::WithOffset,
                        );
                        SourcePositionTable::set_position(
                            line_table.arrow(),
                            code_offset,
                            LineAndColumn { line: info.line.wrapping_add(1), column: info.column.wrapping_add(1) },
                            inlining_id,
                        );
                    } else {
                        rt::object!(vector<SourcePositionInfo, allocator<SourcePositionInfo>>, stack = SourcePosition::inlining_stack_code(&SourcePositionTableIterator::source_position(it), (*this).isolate, AbstractCode::get_code(abstract_code.arrow().arrow().arrow())));
                        // When we have an inlining id and we are doing cross-script inlining,
                        // then the script of the inlined frames may be different to the script
                        // of |shared|.
                        let mut line_and_column = LineAndColumn {
                            line: (*vector::<SourcePositionInfo, allocator<SourcePositionInfo>>::front_mut(stack))
                                .line
                                .wrapping_add(1),
                            column: (*vector::<SourcePositionInfo, allocator<SourcePositionInfo>>::front_mut(stack))
                                .column
                                .wrapping_add(1),
                        };
                        SourcePositionTable::set_position(
                            line_table.arrow(),
                            code_offset,
                            line_and_column,
                            inlining_id,
                        );
                        rt::scoped!(ProfileStackTrace, inline_stack = ProfileStackTrace::new());
                        for pos_info in rt::each(
                            vector::<SourcePositionInfo, allocator<SourcePositionInfo>>::begin_mut(stack).__i,
                            vector::<SourcePositionInfo, allocator<SourcePositionInfo>>::end_mut(stack).__i,
                        ) {
                            if (*pos_info).position.script_offset() == NO_SOURCE_POSITION {
                                continue;
                            }
                            if (*pos_info).script.base.is_null() {
                                continue;
                            }
                            let mut script_pos_info = ScriptPositionInfo::new();
                            Script::get_position_info(
                                (*pos_info).script.arrow().arrow(),
                                (*pos_info).position.script_offset(),
                                &raw mut script_pos_info,
                                OffsetFlag::WithOffset,
                            );
                            line_and_column = LineAndColumn {
                                line: script_pos_info.line.wrapping_add(1),
                                column: script_pos_info.column.wrapping_add(1),
                            };
                            let resource_name: *const i8 = if is_name(Script::name((*pos_info).script.arrow().arrow()))
                            {
                                Self::get_name(
                                    this,
                                    cast::<TaggedObject, Tagged<Name>, Name, Object>(Script::name(
                                        (*pos_info).script.arrow().arrow(),
                                    )),
                                )
                            } else {
                                *EMPTY_RESOURCE_NAME.p()
                            };
                            let mut inline_is_shared_cross_origin =
                                Script::origin_options((*pos_info).script.arrow().arrow()).is_shared_cross_origin();
                            // We need the start line number and column number of the function for
                            // LeafNodeLineNumbers mode. Creating a SourcePositionInfo is a handy
                            // way of getting both easily.
                            rt::local!(
                                start_pos_info = SourcePositionInfo::construct(
                                    (*this).isolate,
                                    SourcePosition::new(
                                        SharedFunctionInfo::start_position((*pos_info).shared.arrow().arrow()),
                                        SourcePosition::NOT_INLINED
                                    ),
                                    DirectHandle::<SharedFunctionInfo>::from_handle((*pos_info).shared)
                                )
                            );
                            let mut t: *mut rt::c_void = std::ptr::null_mut::<rt::c_void>();
                            let a = Self::get_function_name(this, (*pos_info).shared.deref());
                            let a_2 = LineAndColumn {
                                line: (*start_pos_info).line.wrapping_add(1),
                                column: (*start_pos_info).column.wrapping_add(1),
                            };
                            let inline_entry = CodeEntryStorage::create_bool_ref_ref(
                                tag,
                                a,
                                resource_name,
                                a_2,
                                &raw mut t,
                                &raw mut inline_is_shared_cross_origin,
                            );
                            CodeEntry::fill_function_info(inline_entry, (*pos_info).shared.deref());
                            // Create a canonical CodeEntry for each inlined frame and then reuse
                            // them for subsequent inline stacks to avoid a lot of duplication.
                            let cached_entry = get_or_insert_cached_entry(
                                &raw mut cached_inline_entries,
                                inline_entry,
                                (*this).code_entries,
                            );
                            ProfileStackTrace::push_back_move(
                                &raw mut inline_stack,
                                CodeEntryAndPosition { code_entry: cached_entry, line_and_column },
                            );
                        }
                        UnorderedMapProfileStackTrace::emplace::<
                            *mut i32,
                            *mut ProfileStackTrace,
                            *mut i32,
                            ProfileStackTrace,
                            *mut i32,
                            *mut ProfileStackTrace,
                        >(&raw mut inline_stacks, &raw mut inlining_id, &raw mut inline_stack);
                    }
                    SourcePositionTableIterator::advance(it);
                }
            }
        }
        let a = Self::get_function_name(this, shared.deref());
        let a_2 = Self::get_name(this, Self::infer_script_name(this, script_name.deref(), shared.deref()));
        let a_3 = LineAndColumn { line, column };
        (*rec).entry =
            CodeEntryStorage::create_bool_ref(tag, a, a_2, a_3, &raw mut line_table, &raw mut is_shared_cross_origin);
        if !UnorderedMapProfileStackTrace::empty(&raw const inline_stacks) {
            {
                rt::temp!(t, UnorderedSetCodeEntryEquals);
                rt::temp!(t_2, UnorderedMapProfileStackTrace);
                CodeEntry::set_inline_stacks(
                    (*rec).entry,
                    {
                        UnorderedSetCodeEntryEquals::construct_move(t.p(), &raw mut cached_inline_entries);
                        t.live()
                    },
                    {
                        UnorderedMapProfileStackTrace::construct_move(t_2.p(), &raw mut inline_stacks);
                        t_2.live()
                    },
                );
            }
        }
        CodeEntry::fill_function_info((*rec).entry, shared.deref());
        (*rec).instruction_size = AbstractCode::instruction_size(abstract_code.arrow().arrow().arrow()) as u32;
        WeakCodeRegistry::track((*this).weak_code_registry, (*rec).entry, abstract_code);
        Self::dispatch_code_event(this, evt_rec);
    }

    pub unsafe fn code_create_event_wasm_code(
        this: *mut Self,
        tag: CodeTag,
        code: *const WasmCode,
        name: ConstVector<i8>,
        source_url: string_view,
        code_offset: i32,
        script_id: i32,
    ) {
        rt::local!(evt_rec = CodeEventsContainer::construct(CodeEventRecordType::CodeCreation));
        let rec: *mut CodeCreateEventRecord = (*evt_rec).code_create_event_record();
        (*rec).instruction_start = WasmCode::instruction_start(code);
        let source_url_vec = vector_of_with_size::<*const i8, ConstVector<i8>>(source_url.data(), source_url.size());
        let mut t: *mut rt::c_void = std::ptr::null_mut::<rt::c_void>();
        let mut t_2 = true;
        let a = Self::get_name_i8(this, name);
        let a_2 = Self::get_name_i8(this, source_url_vec);
        let a_3 = LineAndColumn { line: 1, column: code_offset.wrapping_add(1) };
        let mut t_3 = CodeEntryCodeType::WASM;
        (*rec).entry = CodeEntryStorage::create_bool(tag, a, a_2, a_3, &raw mut t, &raw mut t_2, &raw mut t_3);
        CodeEntry::set_script_id((*rec).entry, script_id);
        CodeEntry::set_position((*rec).entry, code_offset);
        (*rec).instruction_size = WasmCode::instructions(code).length() as u32;
        Self::dispatch_code_event(this, evt_rec);
    }

    pub unsafe fn callback_event(this: *mut Self, name: DirectHandle<Name>, entry_point: usize) {
        rt::local!(evt_rec = CodeEventsContainer::construct(CodeEventRecordType::CodeCreation));
        let rec: *mut CodeCreateEventRecord = (*evt_rec).code_create_event_record();
        (*rec).instruction_start = entry_point;
        (*rec).entry = CodeEntryStorage::create_str(CodeTag::Callback, Self::get_name(this, name.deref()));
        (*rec).instruction_size = 1;
        Self::dispatch_code_event(this, evt_rec);
    }

    pub unsafe fn getter_callback_event(this: *mut Self, name: DirectHandle<Name>, entry_point: usize) {
        rt::local!(evt_rec = CodeEventsContainer::construct(CodeEventRecordType::CodeCreation));
        let rec: *mut CodeCreateEventRecord = (*evt_rec).code_create_event_record();
        (*rec).instruction_start = entry_point;
        (*rec).entry =
            CodeEntryStorage::create_str(CodeTag::Callback, Self::get_cons_name(this, c"get ".as_ptr(), name.deref()));
        (*rec).instruction_size = 1;
        Self::dispatch_code_event(this, evt_rec);
    }

    pub unsafe fn setter_callback_event(this: *mut Self, name: DirectHandle<Name>, entry_point: usize) {
        rt::local!(evt_rec = CodeEventsContainer::construct(CodeEventRecordType::CodeCreation));
        let rec: *mut CodeCreateEventRecord = (*evt_rec).code_create_event_record();
        (*rec).instruction_start = entry_point;
        (*rec).entry =
            CodeEntryStorage::create_str(CodeTag::Callback, Self::get_cons_name(this, c"set ".as_ptr(), name.deref()));
        (*rec).instruction_size = 1;
        Self::dispatch_code_event(this, evt_rec);
    }

    pub unsafe fn regexp_code_create_event(
        this: *mut Self,
        code: DirectHandle<AbstractCode>,
        escaped_source: DirectHandle<String>,
        flags: Flags<i32, i32, i32>,
    ) {
        rt::local!(evt_rec = CodeEventsContainer::construct(CodeEventRecordType::CodeCreation));
        let rec: *mut CodeCreateEventRecord = (*evt_rec).code_create_event_record();
        (*rec).instruction_start = AbstractCode::instruction_start(code.arrow().arrow().arrow());
        (*rec).entry = CodeEntryStorage::create_2(
            CodeTag::RegExp,
            Self::get_cons_name(
                this,
                c"RegExp: ".as_ptr(),
                <Tagged<Name>>::from_tagged::<String>(escaped_source.deref()),
            ),
            *EMPTY_RESOURCE_NAME.p(),
            LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
            &mut std::ptr::null_mut::<rt::c_void>(),
        );
        (*rec).instruction_size = AbstractCode::instruction_size(code.arrow().arrow().arrow()) as u32;
        WeakCodeRegistry::track((*this).weak_code_registry, (*rec).entry, code);
        Self::dispatch_code_event(this, evt_rec);
    }

    pub unsafe fn code_move_event(this: *mut Self, from: Tagged<InstructionStream>, to: Tagged<InstructionStream>) {
        rt::local!(evt_rec = CodeEventsContainer::construct(CodeEventRecordType::CodeMove));
        let rec: *mut CodeMoveEventRecord = (*evt_rec).code_move_event_record();
        (*rec).from_instruction_start = InstructionStream::instruction_start(from.arrow());
        (*rec).to_instruction_start = InstructionStream::instruction_start(to.arrow());
        Self::dispatch_code_event(this, evt_rec);
    }

    pub unsafe fn bytecode_move_event(this: *mut Self, from: Tagged<BytecodeArray>, to: Tagged<BytecodeArray>) {
        rt::local!(evt_rec = CodeEventsContainer::construct(CodeEventRecordType::CodeMove));
        let rec: *mut CodeMoveEventRecord = (*evt_rec).code_move_event_record();
        (*rec).from_instruction_start = BytecodeArray::get_first_bytecode_address(from.arrow());
        (*rec).to_instruction_start = BytecodeArray::get_first_bytecode_address(to.arrow());
        Self::dispatch_code_event(this, evt_rec);
    }

    pub unsafe fn native_context_move_event(this: *mut Self, from: usize, to: usize) {
        rt::local!(evt_rec = CodeEventsContainer::construct(CodeEventRecordType::NativeContextMove));
        (*(*evt_rec).native_context_move_event_record()).from_address = from;
        (*(*evt_rec).native_context_move_event_record()).to_address = to;
        Self::dispatch_code_event(this, evt_rec);
    }

    pub unsafe fn code_disable_opt_event(
        this: *mut Self,
        code: DirectHandle<AbstractCode>,
        shared: DirectHandle<SharedFunctionInfo>,
    ) {
        rt::local!(evt_rec = CodeEventsContainer::construct(CodeEventRecordType::CodeDisableOpt));
        let rec: *mut CodeDisableOptEventRecord = (*evt_rec).code_disable_opt_event_record();
        (*rec).instruction_start = AbstractCode::instruction_start(code.arrow().arrow().arrow());
        (*rec).bailout_reason =
            get_bailout_reason(SharedFunctionInfo::disabled_optimization_reason(shared.arrow().arrow().arrow()));
        Self::dispatch_code_event(this, evt_rec);
    }

    pub unsafe fn code_deopt_event(
        this: *mut Self,
        code: DirectHandle<Code>,
        kind: DeoptimizeKind,
        pc: usize,
        fp_to_sp_delta: i32,
    ) {
        rt::local!(evt_rec = CodeEventsContainer::construct(CodeEventRecordType::CodeDeopt));
        let rec = &raw mut (*evt_rec).code_deopt_event_record;
        let info = Deoptimizer::compute_deopt_info(code.deref(), pc);
        (*rec).instruction_start = Code::instruction_start(code.arrow().arrow().arrow());
        (*rec).deopt_reason = deoptimize_reason_to_string(info.deopt_reason);
        (*rec).deopt_id = info.deopt_id;
        (*rec).pc = pc;
        (*rec).fp_to_sp_delta = fp_to_sp_delta;
        // When a function is deoptimized, we store the deoptimized frame information
        // for the use of get_deopt_infos().
        Self::attach_deopt_inlined_frames(this, code, rec);
        Self::dispatch_code_event(this, evt_rec);
    }

    pub unsafe fn weak_code_clear_event(this: *mut Self) {
        WeakCodeRegistry::sweep((*this).weak_code_registry, &raw mut (*this).base_listener);
    }

    pub unsafe fn on_heap_object_deletion(this: *mut Self, entry: *mut CodeEntry) {
        rt::local!(evt_rec = CodeEventsContainer::construct(CodeEventRecordType::CodeDelete));
        (*(*evt_rec).code_delete_event_record()).entry = entry;
        Self::dispatch_code_event(this, evt_rec);
    }

    /// Invoked after a mark-sweep cycle.
    pub unsafe fn code_sweep_event(this: *mut Self) {
        WeakCodeRegistry::sweep((*this).weak_code_registry, &raw mut (*this).base_listener);
    }

    pub unsafe fn get_name_i8(this: *mut Self, name: ConstVector<i8>) -> *const i8 {
        // TODO(all): Change {StringsStorage} to accept non-null-terminated strings.
        let mut null_terminated = rt::room!(UniqueArray<i8>);
        <UniqueArray<i8>>::make(&raw mut null_terminated, name.size().wrapping_add(1));
        let _null_terminated = rt::guard(&raw mut null_terminated);
        copy_3::<*const i8, i8>(name.begin(), name.end(), <UniqueArray<i8>>::begin(&raw const null_terminated));
        *<UniqueArray<i8>>::index(&raw const null_terminated, name.size()) = 0;
        Self::get_name_str(this, <UniqueArray<i8>>::begin(&raw const null_terminated))
    }

    pub unsafe fn infer_script_name(
        this: *mut Self,
        name: Tagged<Name>,
        info: Tagged<SharedFunctionInfo>,
    ) -> Tagged<Name> {
        if is_string_heap_object(name.base)
            && String::length(cast::<Tagged<Name>, Tagged<String>, String, Name>(name).arrow()) != 0
        {
            return name;
        }
        if !is_script_heap_object(SharedFunctionInfo::script(info.arrow())) {
            return name;
        }
        let source_url = TaggedObject::from_tagged_impl(
            Script::source_url(
                cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject>(SharedFunctionInfo::script(info.arrow()))
                    .arrow(),
            )
            .base
            .base,
        );
        if is_name(source_url) { cast::<TaggedObject, Tagged<Name>, Name, Object>(source_url) } else { name }
    }

    pub unsafe fn get_function_name(this: *mut Self, shared: Tagged<SharedFunctionInfo>) -> *const i8 {
        match (*this).naming_mode {
            CpuProfilingNamingMode::DebugNaming => {
                Self::get_name_str(this, rt::scoped(SharedFunctionInfo::debug_name_c_str(shared.arrow())).0.get())
            }
            CpuProfilingNamingMode::StandardNaming => {
                Self::get_name(this, <Tagged<Name>>::from_tagged::<String>(SharedFunctionInfo::name(shared.arrow())))
            }
        }
    }

    pub unsafe fn attach_deopt_inlined_frames(
        this: *mut Self,
        code: DirectHandle<Code>,
        rec: *mut CodeDeoptEventRecord,
    ) {
        let deopt_id = (*rec).deopt_id;
        let mut last_position = SourcePosition::unknown();
        let mask = RelocInfo::mode_mask(RelocInfoMode::DEOPT_ID)
            | RelocInfo::mode_mask(RelocInfoMode::DEOPT_SCRIPT_OFFSET)
            | RelocInfo::mode_mask(RelocInfoMode::DEOPT_INLINING_ID);
        (*rec).deopt_frames = std::ptr::null_mut::<CpuProfileDeoptFrame>();
        (*rec).deopt_frame_count = 0;
        {
            rt::local!(it = RelocIterator::construct_with_code(code.deref(), mask));
            'outer: while !RelocIteratorBase::<RelocInfo>::done(it as *const RelocIteratorBase<RelocInfo>) {
                'next: {
                    let info = RelocIteratorBase::<RelocInfo>::rinfo(it as *mut RelocIteratorBase<RelocInfo>);
                    if matches!(RelocInfo::rmode(info), RelocInfoMode::DEOPT_SCRIPT_OFFSET) {
                        let script_offset = RelocInfo::data(info) as i32;
                        RelocIteratorBase::<RelocInfo>::next(it as *mut RelocIteratorBase<RelocInfo>);
                        let inlining_id = RelocInfo::data(RelocIteratorBase::<RelocInfo>::rinfo(
                            it as *mut RelocIteratorBase<RelocInfo>,
                        )) as i32;
                        last_position = SourcePosition::new(script_offset, inlining_id);
                        break 'next;
                    }
                    if matches!(RelocInfo::rmode(info), RelocInfoMode::DEOPT_ID) {
                        if deopt_id != RelocInfo::data(info) as i32 {
                            break 'next;
                        }
                        if !last_position.is_known() {
                            break 'next;
                        }
                        // SourcePosition::inlining_stack allocates a handle for the SFI of each
                        // frame. These don't escape this function, but quickly add up. This
                        // scope limits their lifetime.
                        let _scope = rt::scoped(HandleScope::new((*this).isolate));
                        rt::object!(vector<SourcePositionInfo, allocator<SourcePositionInfo>>, stack = SourcePosition::inlining_stack_code(&raw const last_position, (*this).isolate, code.deref()));
                        let deopt_frames = rt::operator_new_array(rt::array_size::<CpuProfileDeoptFrame>(
                            vector::<SourcePositionInfo, allocator<SourcePositionInfo>>::size(stack),
                            0,
                        )) as *mut CpuProfileDeoptFrame;
                        let mut deopt_frame_count: i32 = 0;
                        for pos_info in rt::each(
                            vector::<SourcePositionInfo, allocator<SourcePositionInfo>>::begin_mut(stack).__i,
                            vector::<SourcePositionInfo, allocator<SourcePositionInfo>>::end_mut(stack).__i,
                        ) {
                            if (*pos_info).position.script_offset() == NO_SOURCE_POSITION {
                                continue;
                            }
                            if (*pos_info).script.base.is_null() {
                                continue;
                            }
                            let script_id = Script::id((*pos_info).script.arrow().arrow());
                            let offset = (*pos_info).position.script_offset() as usize;
                            *deopt_frames.offset(deopt_frame_count as isize) =
                                CpuProfileDeoptFrame { script_id, position: offset };
                            deopt_frame_count = deopt_frame_count.wrapping_add(1);
                        }
                        (*rec).deopt_frames = deopt_frames;
                        (*rec).deopt_frame_count = deopt_frame_count;
                        break 'outer;
                    }
                }
                RelocIteratorBase::<RelocInfo>::next(it as *mut RelocIteratorBase<RelocInfo>);
            }
        }
    }
}
