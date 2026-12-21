// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/profiler/profiler-listener.cc, src/profiler/profiler-listener.h

use std::ptr;
use crate::include::v8_profiler::{CpuProfileDeoptFrame, CpuProfileNode, CpuProfilingNamingMode};
use crate::lib::algorithm::copy;
use crate::lib::hash_table::ne_hash_const_iterator;
use crate::lib::memory::{DefaultDeleteArray, UniquePtrArray, allocator, default_delete, unique_ptr};
use crate::lib::string_view::string_view;
use crate::lib::unordered_map::UnorderedMapProfileStackTrace;
use crate::lib::unordered_set::UnorderedSetCodeEntryEquals;
use crate::lib::vector::{ProfileStackTrace, vector};
use crate::src::base::flags::Flags;
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::{Vector, vector_of_with_size};
use crate::src::baseline::bytecode_offset_iterator::BytecodeOffsetIterator;
use crate::src::codegen::bailout_reason::get_bailout_reason;
use crate::src::codegen::reloc_info::{RelocInfo, RelocInfoMode, RelocIterator};
use crate::src::codegen::source_position::{SourcePosition, SourcePositionInfo};
use crate::src::codegen::source_position_table::{FunctionEntryFilter, IterationFilter, SourcePositionTableIterator};
use crate::src::common::globals::{DeoptimizeKind, NO_SOURCE_POSITION};
use crate::src::copies::lib::memory::make_unique_bytecode_offset_iterator;
use crate::src::deoptimizer::deoptimize_reason::deoptimize_reason_to_string;
use crate::src::deoptimizer::deoptimizer::Deoptimizer;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, HandleScope, Handle_2};
use crate::src::logging::code_events::{CodeTag, LogEventListener};
use crate::src::objects::abstract_code::AbstractCode;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::cast;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::heap_object::{HeapObject, is_name, is_script_heap_object, is_string_heap_object};
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::name::Name;
use crate::src::objects::objects::Object;
use crate::src::objects::script::{OffsetFlag, Script, ScriptPositionInfo};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::profiler::cpu_profiler::{
    CodeCreateEventRecord, CodeDeoptEventRecord, CodeDisableOptEventRecord, CodeEventRecordType, CodeEventsContainer,
    CodeMoveEventRecord,
};
use crate::src::profiler::profile_generator::{
    CodeEntry, CodeEntryAndPosition, CodeEntryCodeType, CodeEntryStorage, EMPTY_RESOURCE_NAME, LineAndColumn,
    SourcePositionTable,
};
use crate::src::profiler::weak_code_registry::{WeakCodeRegistry, WeakCodeRegistryListener, WeakCodeRegistryListenerVtable};
use crate::src::utils::allocation::Malloced;
use crate::src::wasm::wasm_code_manager::WasmCode;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeEventObserver {
    pub vptr: Ptr<rt::Table>,
}

impl CodeEventObserver {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(CODE_EVENT_OBSERVER_VTABLE)) } }

    #[inline(always)]
    pub unsafe fn code_event_handler(&self, evt_rec: Ptr<CodeEventsContainer>) {
        ((*self.p().cast::<Ptr<CodeEventObserverVtable>>()).code_event_handler)(self.p().raw(), evt_rec.raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) {}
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
        type_info: ptr::null(),
        slots: CodeEventObserverVtable {
            code_event_handler: |p0, p1| rt::pure_virtual(),
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfilerListener {
    pub base_log_event_listener: LogEventListener,
    pub base_listener: WeakCodeRegistryListener,
    pub isolate: Ptr<Isolate>,
    pub observer: Ptr<CodeEventObserver>,
    pub code_entries: Ptr<CodeEntryStorage>,
    pub weak_code_registry: Ptr<WeakCodeRegistry>,
    pub naming_mode: CpuProfilingNamingMode,
}

rt::derives!(ProfilerListener, base_log_event_listener: LogEventListener);

impl ProfilerListener {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<ProfilerListenerVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn shared_function_info_move_event(&self, from: usize, to: usize) {}

    #[inline]
    pub unsafe fn code_moving_gc_event(&self) {}

    #[inline]
    pub unsafe fn code_dependency_change_event(
        &self,
        code: Tagged<Code>,
        sfi: Tagged<SharedFunctionInfo>,
        reason: Ptr<i8>,
    ) {
    }

    #[inline]
    pub unsafe fn get_name(&self, name: Tagged<Name>) -> Ptr<i8> { self.code_entries.strings().get_name(name) }

    #[inline]
    pub unsafe fn get_name_str(&self, name: Ptr<i8>) -> Ptr<i8> { self.code_entries.strings().get_copy(name) }

    #[inline]
    pub unsafe fn get_cons_name(&self, prefix: Ptr<i8>, name: Tagged<Name>) -> Ptr<i8> {
        self.code_entries.strings().get_cons_name(prefix, name)
    }

    #[inline(always)]
    pub unsafe fn dispatch_code_event(&self, evt_rec: Ptr<CodeEventsContainer>) {
        self.observer.code_event_handler(evt_rec);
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
    pub code_create_event_5: unsafe fn(*mut ProfilerListener, u8, *const WasmCode, Vector<i8>, string_view, i32, i32),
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
    unsafe fn destroy(this: *mut ProfilerListener) { ProfilerListener::destroy(&*this) }
}

pub static PROFILER_LISTENER_VTABLE: rt::Const<(
    rt::VTable<ProfilerListenerVtable>,
    rt::VTable<WeakCodeRegistryListenerVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ProfilerListenerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            code_create_event: |p0, p1, p2, p3| unsafe {
                (*p0).code_create_event(CodeTag::from_raw(p1), rt::same_bytes(p2), Ptr::new(p3))
            },
            code_create_event_2: |p0, p1, p2, p3| unsafe {
                (*p0).code_create_event_name(CodeTag::from_raw(p1), rt::same_bytes(p2), rt::same_bytes(p3))
            },
            code_create_event_3: |p0, p1, p2, p3, p4| unsafe {
                (*p0).code_create_event_shared_function_info(
                    CodeTag::from_raw(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            code_create_event_4: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                (*p0).code_create_event_shared_function_info_with_line(
                    CodeTag::from_raw(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                    p5,
                    p6,
                )
            },
            code_create_event_5: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                (*p0).code_create_event_wasm_code(CodeTag::from_raw(p1), Ptr::new(p2), p3, p4, p5, p6)
            },
            callback_event: |p0, p1, p2| unsafe { (*p0).callback_event(rt::same_bytes(p1), p2) },
            getter_callback_event: |p0, p1, p2| unsafe { (*p0).getter_callback_event(rt::same_bytes(p1), p2) },
            setter_callback_event: |p0, p1, p2| unsafe { (*p0).setter_callback_event(rt::same_bytes(p1), p2) },
            regexp_code_create_event: |p0, p1, p2, p3| unsafe {
                (*p0).regexp_code_create_event(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
            },
            code_move_event: |p0, p1, p2| unsafe { (*p0).code_move_event(rt::same_bytes(p1), rt::same_bytes(p2)) },
            bytecode_move_event: |p0, p1, p2| unsafe {
                (*p0).bytecode_move_event(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            shared_function_info_move_event: |p0, p1, p2| unsafe { (*p0).shared_function_info_move_event(p1, p2) },
            native_context_move_event: |p0, p1, p2| unsafe { (*p0).native_context_move_event(p1, p2) },
            code_moving_gc_event: |p0| unsafe { (*p0).code_moving_gc_event() },
            code_disable_opt_event: |p0, p1, p2| unsafe {
                (*p0).code_disable_opt_event(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            code_deopt_event: |p0, p1, p2, p3, p4| unsafe {
                (*p0).code_deopt_event(rt::same_bytes(p1), DeoptimizeKind::from_raw(p2), p3, p4)
            },
            code_dependency_change_event: |p0, p1, p2, p3| unsafe {
                (*p0).code_dependency_change_event(rt::same_bytes(p1), rt::same_bytes(p2), Ptr::new(p3))
            },
            weak_code_clear_event: |p0| unsafe { (*p0).weak_code_clear_event() },
            is_listening_to_code_events: |p0| unsafe {
                Ptr::new(p0 as *mut LogEventListener).is_listening_to_code_events()
            },
            allows_code_compaction: |p0| unsafe { Ptr::new(p0 as *mut LogEventListener).allows_code_compaction() },
            on_heap_object_deletion: |p0, p1| unsafe { (*p0).on_heap_object_deletion(Ptr::new(p1)) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(ProfilerListener, base_listener) as isize),
        type_info: ptr::null(),
        slots: WeakCodeRegistryListenerVtable {
            on_heap_object_deletion: |p0, p1| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(ProfilerListener, base_listener))
                    .cast::<ProfilerListener>()
                    .on_heap_object_deletion(Ptr::new(p1))
            },
        },
    },
));

impl ProfilerListener {
    pub unsafe fn construct(
        &self,
        isolate: Ptr<Isolate>,
        observer: Ptr<CodeEventObserver>,
        code_entry_storage: Ptr<CodeEntryStorage>,
        weak_code_registry: Ptr<WeakCodeRegistry>,
        naming_mode: CpuProfilingNamingMode,
    ) {
        *self.p().cast::<LogEventListener>().m() = LogEventListener::new();
        self.m().base_listener = WeakCodeRegistryListener::new();
        self.m().vptr = Ptr::new(rt::table!(PROFILER_LISTENER_VTABLE));
        self.m().base_listener.vptr = Ptr::new(rt::table!(PROFILER_LISTENER_VTABLE, 1));
        self.m().isolate = isolate;
        self.m().observer = observer;
        self.m().code_entries = code_entry_storage;
        self.m().weak_code_registry = weak_code_registry;
        self.m().naming_mode = naming_mode;
    }

    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(PROFILER_LISTENER_VTABLE));
        self.m().base_listener.vptr = Ptr::new(rt::table!(PROFILER_LISTENER_VTABLE, 1));
        LogEventListener::destroy(self);
    }

    pub unsafe fn code_create_event(&self, tag: CodeTag, code: DirectHandle<AbstractCode>, name: Ptr<i8>) {
        rt::local!(evt_rec = CodeEventsContainer::construct(CodeEventRecordType::CodeCreation));
        let rec: Ptr<CodeCreateEventRecord> = evt_rec.code_create_event_record();
        rec.m().instruction_start = code.instruction_start();
        let mut t: Ptr<rt::c_void> = Ptr::null();
        let a = self.get_name_str(name);
        let a_2 =
            LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO };
        rec.m().entry = CodeEntryStorage::create_2(tag, a, *EMPTY_RESOURCE_NAME.p(), a_2, t.p());
        rec.m().instruction_size = code.instruction_size() as u32;
        self.weak_code_registry.track(rec.entry, code);
        self.dispatch_code_event(evt_rec);
    }

    pub unsafe fn code_create_event_name(
        &self,
        tag: CodeTag,
        code: DirectHandle<AbstractCode>,
        name: DirectHandle<Name>,
    ) {
        rt::local!(evt_rec = CodeEventsContainer::construct(CodeEventRecordType::CodeCreation));
        let rec: Ptr<CodeCreateEventRecord> = evt_rec.code_create_event_record();
        rec.m().instruction_start = code.instruction_start();
        let mut t: Ptr<rt::c_void> = Ptr::null();
        let a = self.get_name(name.deref());
        let a_2 =
            LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO };
        rec.m().entry = CodeEntryStorage::create_2(tag, a, *EMPTY_RESOURCE_NAME.p(), a_2, t.p());
        rec.m().instruction_size = code.instruction_size() as u32;
        self.weak_code_registry.track(rec.entry, code);
        self.dispatch_code_event(evt_rec);
    }

    pub unsafe fn code_create_event_shared_function_info(
        &self,
        tag: CodeTag,
        code: DirectHandle<AbstractCode>,
        shared: DirectHandle<SharedFunctionInfo>,
        script_name: DirectHandle<Name>,
    ) {
        rt::local!(evt_rec = CodeEventsContainer::construct(CodeEventRecordType::CodeCreation));
        let rec: Ptr<CodeCreateEventRecord> = evt_rec.code_create_event_record();
        rec.m().instruction_start = code.instruction_start();
        {
            let mut t: Ptr<rt::c_void> = Ptr::null();
            rt::scoped!(UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>, t_2 = shared.debug_name_c_str());
            let a = self.get_name_str(t_2.get());
            let a_2 = self.get_name(self.infer_script_name(script_name.deref(), shared.deref()));
            let a_3 = LineAndColumn {
                line: CpuProfileNode::NO_LINE_NUMBER_INFO,
                column: CpuProfileNode::NO_COLUMN_NUMBER_INFO,
            };
            rec.m().entry = CodeEntryStorage::create_2(tag, a, a_2, a_3, t.p());
        }
        rec.entry.fill_function_info(shared.deref());
        rec.m().instruction_size = code.instruction_size() as u32;
        self.weak_code_registry.track(rec.entry, code);
        self.dispatch_code_event(evt_rec);
    }
}

pub unsafe fn get_or_insert_cached_entry(
    entries: Ptr<UnorderedSetCodeEntryEquals>,
    search_value: Ptr<CodeEntry>,
    storage: Ptr<CodeEntryStorage>,
) -> Ptr<CodeEntry> {
    let it = entries.find_mut(search_value.p());
    if ne_hash_const_iterator(it, entries.end_mut()) {
        storage.dec_ref(search_value);
        return *it.deref();
    }
    entries.insert_copy(search_value.p());
    search_value
}

impl ProfilerListener {
    pub unsafe fn code_create_event_shared_function_info_with_line(
        &self,
        tag: CodeTag,
        abstract_code: DirectHandle<AbstractCode>,
        shared: DirectHandle<SharedFunctionInfo>,
        script_name: DirectHandle<Name>,
        line: i32,
        column: i32,
    ) {
        rt::local!(evt_rec = CodeEventsContainer::construct(CodeEventRecordType::CodeCreation));
        let rec: Ptr<CodeCreateEventRecord> = evt_rec.code_create_event_record();
        rec.m().instruction_start = abstract_code.instruction_start();
        rt::scoped!(unique_ptr<SourcePositionTable, default_delete<SourcePositionTable>>, line_table = unique_ptr::<SourcePositionTable, default_delete<SourcePositionTable>>::new());
        rt::scoped!(UnorderedMapProfileStackTrace, inline_stacks = UnorderedMapProfileStackTrace::new());
        rt::scoped!(UnorderedSetCodeEntryEquals, cached_inline_entries = UnorderedSetCodeEntryEquals::new());
        let mut is_shared_cross_origin = false;
        if is_script_heap_object(shared.script()) {
            let script = <DirectHandle<Script>>::with_object(
                cast::<Script, HeapObject, _, Tagged<Script>>(shared.script()),
                self.isolate,
            );
            line_table.reset::<(), (), (), ()>(rt::new_at(
                Malloced::operator_new(size_of::<SourcePositionTable>()).cast::<SourcePositionTable>(),
                SourcePositionTable::new(),
            ));
            is_shared_cross_origin = script.origin_options().is_shared_cross_origin();
            let is_baseline = matches!(abstract_code.kind(), CodeKind::BASELINE);
            let source_position_table =
                Handle_2::with_object(abstract_code.source_position_table(self.isolate, shared.deref()), self.isolate);
            rt::scoped!(unique_ptr<BytecodeOffsetIterator, default_delete<BytecodeOffsetIterator>>, baseline_iterator = unique_ptr::<BytecodeOffsetIterator, default_delete<BytecodeOffsetIterator>>::new());
            if is_baseline {
                let bytecodes = Handle_2::with_object(shared.get_bytecode_array_isolate(self.isolate), self.isolate);
                let bytecode_offsets =
                    Handle_2::with_object(abstract_code.get_code().bytecode_offset_table(), self.isolate);
                baseline_iterator.assign_move::<(), (), ()>(Ptr::to(
                    &mut rt::scoped(make_unique_bytecode_offset_iterator(bytecode_offsets, bytecodes)).0,
                ));
            }
            // Add each position to the source position table and store inlining stacks
            // for inline positions. We store almost the same information in the
            // profiler as is stored on the code object, except that we transform source
            // positions to line numbers here, because we only care about attributing
            // ticks to a given line.
            rt::local!(
                it = SourcePositionTableIterator::construct_handle(
                    source_position_table,
                    IterationFilter::JavaScriptOnly,
                    FunctionEntryFilter::SkipFunctionEntry
                )
            );
            while !it.done() {
                let position = it.source_position().script_offset();
                let mut inlining_id = it.source_position().inlining_id();
                let mut code_offset = it.code_offset();
                if is_baseline {
                    // Use the bytecode offset to calculate pc offset for baseline code.
                    baseline_iterator.advance_to_bytecode_offset(code_offset);
                    code_offset = baseline_iterator.current_pc_start_offset() as i32;
                }
                if inlining_id == SourcePosition::NOT_INLINED {
                    let mut info = ScriptPositionInfo::new();
                    script.get_position_info(position, info.p(), OffsetFlag::WithOffset);
                    line_table.set_position(
                        code_offset,
                        LineAndColumn { line: info.line.wrapping_add(1), column: info.column.wrapping_add(1) },
                        inlining_id,
                    );
                } else {
                    rt::dcheck!(!is_baseline);
                    // DCHECK(IsCode(*abstract_code));
                    rt::object!(vector<SourcePositionInfo, allocator<SourcePositionInfo>>, stack = it.source_position().inlining_stack_code(self.isolate, abstract_code.get_code()));
                    // DCHECK(!stack.empty());
                    // When we have an inlining id and we are doing cross-script inlining,
                    // then the script of the inlined frames may be different to the script
                    // of |shared|.
                    let mut line_and_column = LineAndColumn {
                        line: stack.front_mut().line.wrapping_add(1),
                        column: stack.front_mut().column.wrapping_add(1),
                    };
                    line_table.set_position(code_offset, line_and_column, inlining_id);
                    rt::scoped!(ProfileStackTrace, inline_stack = ProfileStackTrace::new());
                    for pos_info in rt::each(stack.begin_mut().__i, stack.end_mut().__i) {
                        if pos_info.position.script_offset() == NO_SOURCE_POSITION {
                            continue;
                        }
                        if pos_info.script.base.is_null() {
                            continue;
                        }
                        let mut script_pos_info = ScriptPositionInfo::new();
                        pos_info.script.get_position_info(
                            pos_info.position.script_offset(),
                            script_pos_info.p(),
                            OffsetFlag::WithOffset,
                        );
                        line_and_column = LineAndColumn {
                            line: script_pos_info.line.wrapping_add(1),
                            column: script_pos_info.column.wrapping_add(1),
                        };
                        let resource_name: Ptr<i8> = if is_name(pos_info.script.name()) {
                            self.get_name(cast::<Name, Object, _, _>(pos_info.script.name()))
                        } else {
                            *EMPTY_RESOURCE_NAME.p()
                        };
                        let mut inline_is_shared_cross_origin =
                            pos_info.script.origin_options().is_shared_cross_origin();
                        // We need the start line number and column number of the function for
                        // LeafNodeLineNumbers mode. Creating a SourcePositionInfo is a handy
                        // way of getting both easily.
                        rt::local!(
                            start_pos_info = SourcePositionInfo::construct(
                                self.isolate,
                                SourcePosition::new(pos_info.shared.start_position(), SourcePosition::NOT_INLINED),
                                DirectHandle::from_handle(pos_info.shared)
                            )
                        );
                        let mut t: Ptr<rt::c_void> = Ptr::null();
                        let a = self.get_function_name(pos_info.shared.deref());
                        let a_2 = LineAndColumn {
                            line: start_pos_info.line.wrapping_add(1),
                            column: start_pos_info.column.wrapping_add(1),
                        };
                        let inline_is_shared_cross_origin_2 = inline_is_shared_cross_origin.p();
                        let inline_entry = CodeEntryStorage::create_bool_ref_ref(
                            tag,
                            a,
                            resource_name,
                            a_2,
                            t.p(),
                            inline_is_shared_cross_origin_2,
                        );
                        inline_entry.fill_function_info(pos_info.shared.deref());
                        // Create a canonical CodeEntry for each inlined frame and then reuse
                        // them for subsequent inline stacks to avoid a lot of duplication.
                        let cached_entry =
                            get_or_insert_cached_entry(cached_inline_entries.p(), inline_entry, self.code_entries);
                        inline_stack.push_back_move(CodeEntryAndPosition { code_entry: cached_entry, line_and_column });
                    }
                    // DCHECK(!inline_stack.empty());
                    inline_stacks.emplace_ref_2(inlining_id.p(), inline_stack.p());
                }
                it.advance();
            }
        }
        let a = self.get_function_name(shared.deref());
        let a_2 = self.get_name(self.infer_script_name(script_name.deref(), shared.deref()));
        let a_3 = LineAndColumn { line, column };
        let line_table_2 = line_table.p();
        let is_shared_cross_origin_2 = is_shared_cross_origin.p();
        rec.m().entry = CodeEntryStorage::create_bool_ref(tag, a, a_2, a_3, line_table_2, is_shared_cross_origin_2);
        if !inline_stacks.empty() {
            rt::temp!(t, UnorderedSetCodeEntryEquals);
            rt::temp!(t_2, UnorderedMapProfileStackTrace);
            rec.entry.set_inline_stacks(
                {
                    t.p().construct_move(cached_inline_entries.p());
                    t.live()
                },
                {
                    t_2.p().construct_move(inline_stacks.p());
                    t_2.live()
                },
            );
        }
        rec.entry.fill_function_info(shared.deref());
        rec.m().instruction_size = abstract_code.instruction_size() as u32;
        self.weak_code_registry.track(rec.entry, abstract_code);
        self.dispatch_code_event(evt_rec);
    }

    pub unsafe fn code_create_event_wasm_code(
        &self,
        tag: CodeTag,
        code: Ptr<WasmCode>,
        name: Vector<i8>,
        source_url: string_view,
        code_offset: i32,
        script_id: i32,
    ) {
        rt::local!(evt_rec = CodeEventsContainer::construct(CodeEventRecordType::CodeCreation));
        let rec: Ptr<CodeCreateEventRecord> = evt_rec.code_create_event_record();
        rec.m().instruction_start = code.instruction_start();
        let source_url_vec = vector_of_with_size(source_url.data(), source_url.size());
        let mut t: Ptr<rt::c_void> = Ptr::null();
        let mut t_2 = true;
        let a = self.get_name_i8(name);
        let a_2 = self.get_name_i8(source_url_vec);
        let a_3 = LineAndColumn { line: 1, column: code_offset.wrapping_add(1) };
        let mut t_3 = CodeEntryCodeType::WASM;
        rec.m().entry = CodeEntryStorage::create_bool(tag, a, a_2, a_3, t.p(), t_2.p(), t_3.p());
        rec.entry.set_script_id(script_id);
        rec.entry.set_position(code_offset);
        rec.m().instruction_size = code.instructions().length() as u32;
        self.dispatch_code_event(evt_rec);
    }

    pub unsafe fn callback_event(&self, name: DirectHandle<Name>, entry_point: usize) {
        rt::local!(evt_rec = CodeEventsContainer::construct(CodeEventRecordType::CodeCreation));
        let rec: Ptr<CodeCreateEventRecord> = evt_rec.code_create_event_record();
        rec.m().instruction_start = entry_point;
        rec.m().entry = CodeEntryStorage::create_str(CodeTag::Callback, self.get_name(name.deref()));
        rec.m().instruction_size = 1;
        self.dispatch_code_event(evt_rec);
    }

    pub unsafe fn getter_callback_event(&self, name: DirectHandle<Name>, entry_point: usize) {
        rt::local!(evt_rec = CodeEventsContainer::construct(CodeEventRecordType::CodeCreation));
        let rec: Ptr<CodeCreateEventRecord> = evt_rec.code_create_event_record();
        rec.m().instruction_start = entry_point;
        rec.m().entry = CodeEntryStorage::create_str(CodeTag::Callback, self.get_cons_name(c"get ".p(), name.deref()));
        rec.m().instruction_size = 1;
        self.dispatch_code_event(evt_rec);
    }

    pub unsafe fn setter_callback_event(&self, name: DirectHandle<Name>, entry_point: usize) {
        rt::local!(evt_rec = CodeEventsContainer::construct(CodeEventRecordType::CodeCreation));
        let rec: Ptr<CodeCreateEventRecord> = evt_rec.code_create_event_record();
        rec.m().instruction_start = entry_point;
        rec.m().entry = CodeEntryStorage::create_str(CodeTag::Callback, self.get_cons_name(c"set ".p(), name.deref()));
        rec.m().instruction_size = 1;
        self.dispatch_code_event(evt_rec);
    }

    pub unsafe fn regexp_code_create_event(
        &self,
        code: DirectHandle<AbstractCode>,
        escaped_source: DirectHandle<String>,
        flags: Flags<i32, i32, i32>,
    ) {
        rt::local!(evt_rec = CodeEventsContainer::construct(CodeEventRecordType::CodeCreation));
        let rec: Ptr<CodeCreateEventRecord> = evt_rec.code_create_event_record();
        rec.m().instruction_start = code.instruction_start();
        rec.m().entry = CodeEntryStorage::create_2(
            CodeTag::RegExp,
            self.get_cons_name(c"RegExp: ".p(), Tagged::from_tagged(escaped_source.deref())),
            *EMPTY_RESOURCE_NAME.p(),
            LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
            Ptr::to(&mut Ptr::null()),
        );
        rec.m().instruction_size = code.instruction_size() as u32;
        self.weak_code_registry.track(rec.entry, code);
        self.dispatch_code_event(evt_rec);
    }

    pub unsafe fn code_move_event(&self, from: Tagged<InstructionStream>, to: Tagged<InstructionStream>) {
        rt::local!(evt_rec = CodeEventsContainer::construct(CodeEventRecordType::CodeMove));
        let rec: Ptr<CodeMoveEventRecord> = evt_rec.code_move_event_record();
        rec.m().from_instruction_start = from.instruction_start();
        rec.m().to_instruction_start = to.instruction_start();
        self.dispatch_code_event(evt_rec);
    }

    pub unsafe fn bytecode_move_event(&self, from: Tagged<BytecodeArray>, to: Tagged<BytecodeArray>) {
        rt::local!(evt_rec = CodeEventsContainer::construct(CodeEventRecordType::CodeMove));
        let rec: Ptr<CodeMoveEventRecord> = evt_rec.code_move_event_record();
        rec.m().from_instruction_start = from.get_first_bytecode_address();
        rec.m().to_instruction_start = to.get_first_bytecode_address();
        self.dispatch_code_event(evt_rec);
    }

    pub unsafe fn native_context_move_event(&self, from: usize, to: usize) {
        rt::local!(evt_rec = CodeEventsContainer::construct(CodeEventRecordType::NativeContextMove));
        evt_rec.native_context_move_event_record().m().from_address = from;
        evt_rec.native_context_move_event_record().m().to_address = to;
        self.dispatch_code_event(evt_rec);
    }

    pub unsafe fn code_disable_opt_event(
        &self,
        code: DirectHandle<AbstractCode>,
        shared: DirectHandle<SharedFunctionInfo>,
    ) {
        rt::local!(evt_rec = CodeEventsContainer::construct(CodeEventRecordType::CodeDisableOpt));
        let rec: Ptr<CodeDisableOptEventRecord> = evt_rec.code_disable_opt_event_record();
        rec.m().instruction_start = code.instruction_start();
        rec.m().bailout_reason = get_bailout_reason(shared.disabled_optimization_reason());
        self.dispatch_code_event(evt_rec);
    }

    pub unsafe fn code_deopt_event(
        &self,
        code: DirectHandle<Code>,
        kind: DeoptimizeKind,
        pc: usize,
        fp_to_sp_delta: i32,
    ) {
        rt::local!(evt_rec = CodeEventsContainer::construct(CodeEventRecordType::CodeDeopt));
        let rec = evt_rec.code_deopt_event_record.p();
        let info = Deoptimizer::compute_deopt_info(code.deref(), pc);
        rec.m().instruction_start = code.instruction_start();
        rec.m().deopt_reason = deoptimize_reason_to_string(info.deopt_reason);
        rec.m().deopt_id = info.deopt_id;
        rec.m().pc = pc;
        rec.m().fp_to_sp_delta = fp_to_sp_delta;
        // When a function is deoptimized, we store the deoptimized frame information
        // for the use of get_deopt_infos().
        self.attach_deopt_inlined_frames(code, rec);
        self.dispatch_code_event(evt_rec);
    }

    pub unsafe fn weak_code_clear_event(&self) { self.weak_code_registry.sweep(self.base_listener.p()); }

    pub unsafe fn on_heap_object_deletion(&self, entry: Ptr<CodeEntry>) {
        rt::local!(evt_rec = CodeEventsContainer::construct(CodeEventRecordType::CodeDelete));
        evt_rec.code_delete_event_record().m().entry = entry;
        self.dispatch_code_event(evt_rec);
    }

    /// Invoked after a mark-sweep cycle.
    pub unsafe fn code_sweep_event(&self) { self.weak_code_registry.sweep(self.base_listener.p()); }

    pub unsafe fn get_name_i8(&self, name: Vector<i8>) -> Ptr<i8> {
        // TODO(all): Change {StringsStorage} to accept non-null-terminated strings.
        rt::object!(mut null_terminated = UniqueArray::<i8>::make(name.size().wrapping_add(1)));
        copy::<_, _, i8>(name.begin(), name.end(), null_terminated.begin());
        *null_terminated.index(name.size()).m() = 0;
        self.get_name_str(null_terminated.begin())
    }

    pub unsafe fn infer_script_name(&self, name: Tagged<Name>, info: Tagged<SharedFunctionInfo>) -> Tagged<Name> {
        if is_string_heap_object(name.base) && cast::<String, Name, _, Tagged<String>>(name).length() != 0 {
            return name;
        }
        if !is_script_heap_object(info.script()) {
            return name;
        }
        let source_url = TaggedObject::from_tagged_impl(
            cast::<Script, HeapObject, _, Tagged<Script>>(info.script()).source_url().base.base,
        );
        if is_name(source_url) { cast::<Name, Object, _, Tagged<Name>>(source_url) } else { name }
    }

    pub unsafe fn get_function_name(&self, shared: Tagged<SharedFunctionInfo>) -> Ptr<i8> {
        match self.naming_mode {
            CpuProfilingNamingMode::DebugNaming => self.get_name_str(rt::scoped(shared.debug_name_c_str()).0.get()),
            CpuProfilingNamingMode::StandardNaming => self.get_name(Tagged::from_tagged(shared.name())),
        }
    }

    pub unsafe fn attach_deopt_inlined_frames(&self, code: DirectHandle<Code>, rec: Ptr<CodeDeoptEventRecord>) {
        let deopt_id = rec.deopt_id;
        let mut last_position = SourcePosition::unknown();
        let mask = RelocInfo::mode_mask(RelocInfoMode::DEOPT_ID)
            | RelocInfo::mode_mask(RelocInfoMode::DEOPT_SCRIPT_OFFSET)
            | RelocInfo::mode_mask(RelocInfoMode::DEOPT_INLINING_ID);
        rec.m().deopt_frames = Ptr::null();
        rec.m().deopt_frame_count = 0;
        rt::local!(it = RelocIterator::construct_with_code(code.deref(), mask));
        'outer: while !it.done() {
            'next: {
                let info = it.rinfo();
                if matches!(info.rmode(), RelocInfoMode::DEOPT_SCRIPT_OFFSET) {
                    let script_offset = info.data() as i32;
                    it.next();
                    // DCHECK(it.rinfo()->rmode() == RelocInfo::DEOPT_INLINING_ID);
                    let inlining_id = it.rinfo().data() as i32;
                    last_position = SourcePosition::new(script_offset, inlining_id);
                    break 'next;
                }
                if matches!(info.rmode(), RelocInfoMode::DEOPT_ID) {
                    if deopt_id != info.data() as i32 {
                        break 'next;
                    }
                    if !last_position.is_known() {
                        break 'next;
                    }
                    // SourcePosition::inlining_stack allocates a handle for the SFI of each
                    // frame. These don't escape this function, but quickly add up. This
                    // scope limits their lifetime.
                    let _scope = rt::scoped(HandleScope::new(self.isolate));
                    rt::object!(vector<SourcePositionInfo, allocator<SourcePositionInfo>>, stack = last_position.inlining_stack_code(self.isolate, code.deref()));
                    let deopt_frames = rt::operator_new_array(rt::array_size::<CpuProfileDeoptFrame>(stack.size(), 0))
                        .cast::<CpuProfileDeoptFrame>();
                    let mut deopt_frame_count: i32 = 0;
                    for pos_info in rt::each(stack.begin_mut().__i, stack.end_mut().__i) {
                        if pos_info.position.script_offset() == NO_SOURCE_POSITION {
                            continue;
                        }
                        if pos_info.script.base.is_null() {
                            continue;
                        }
                        let script_id = pos_info.script.id();
                        let offset = pos_info.position.script_offset() as usize;
                        *deopt_frames.offset(deopt_frame_count as isize).m() =
                            CpuProfileDeoptFrame { script_id, position: offset };
                        deopt_frame_count = deopt_frame_count.wrapping_add(1);
                    }
                    rec.m().deopt_frames = deopt_frames;
                    rec.m().deopt_frame_count = deopt_frame_count;
                    break 'outer;
                }
            }
            it.next();
        }
    }
}
