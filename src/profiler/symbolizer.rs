// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/profiler/symbolizer.cc, src/profiler/symbolizer.h

use crate::builtin_definitions::builtin;
use crate::include::v8_internal::kNullAddress;
use crate::include::v8_profiler::CpuProfileNode;
use crate::include::v8_unwinder::{
    ATOMICS_WAIT, BYTECODE_COMPILER, COMPILER, EXTERNAL, GC, IDLE, IDLE_EXTERNAL, IsExternal, JS, LOGGING, OTHER,
    PARSER, StateTag,
};
use crate::lib::__vector::vector::ProfileStackTrace;
use crate::src::base::logging::V8_Fatal;
use crate::src::flags::flags::v8_flags;
use crate::src::profiler::profile_generator::{CodeEntry, CodeEntryAndPosition, InstructionStreamMap, LineAndColumn};
use crate::src::profiler::profiler_stats::ProfilerStats;
use crate::src::profiler::tick_sample::TickSample;

impl Symbolizer {
    pub unsafe fn ctor(this: *mut Self, instruction_stream_map: *mut InstructionStreamMap) {
        (*this).code_map_ = instruction_stream_map;
    }

    pub unsafe fn FindEntry(this: *mut Self, address: usize, out_instruction_start: *mut usize) -> *mut CodeEntry {
        InstructionStreamMap::FindEntry((*this).code_map_, address, out_instruction_start)
    }
}

pub unsafe fn EntryForVMState(tag: StateTag) -> *mut CodeEntry {
    match tag {
        GC => return CodeEntry::gc_entry(),
        // DOM events handlers are reported as OTHER / EXTERNAL entries.
        // To avoid confusing people, let's put all these entries into
        // one bucket.
        JS | PARSER | COMPILER | BYTECODE_COMPILER | ATOMICS_WAIT | OTHER | IDLE_EXTERNAL | EXTERNAL | LOGGING => {
            return CodeEntry::program_entry();
        }
        IDLE => return CodeEntry::idle_entry(),
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn UnwindInlineStack(
    entry: *mut CodeEntry,
    pc_offset: i32,
    stack_trace: *mut ProfileStackTrace,
    first_js_frame: *mut CodeEntryAndPosition,
) {
    let entry_pos = CodeEntry::GetSourcePosition(entry, pc_offset);
    let inline_stack = CodeEntry::GetInlineStack(entry, pc_offset);
    // Update the first JS frame if we haven't recorded a JS entry yet.
    if (*first_js_frame).code_entry.is_null() {
        (*first_js_frame).code_entry = entry;
        (*first_js_frame).line_and_column = entry_pos;
    }
    if !inline_stack.is_null() {
        let topmost_frame_index = ProfileStackTrace::size(stack_trace);
        for inline_stack_entry in rt::values(
            ProfileStackTrace::begin_const(inline_stack).__i_,
            ProfileStackTrace::end_const(inline_stack).__i_,
        ) {
            ProfileStackTrace::__Cr_push_back_T_7444b(stack_trace, inline_stack_entry);
        }
        // This is a bit of a messy hack. The position for the most-inlined
        // frame (the function at the end of the chain of function calls) has
        // the wrong position in inline_stack. The actual position in
        // this function is stored in the SourcePositionTable in entry. We fix
        // up the position for the most-inlined frame here.
        // TODO(petermarshall): Remove this and use a tree with a node per
        // inlining_id.
        (*ProfileStackTrace::op_index(stack_trace, topmost_frame_index)).line_and_column = entry_pos;
    } else {
        ProfileStackTrace::__Cr_push_back_T_780bf(
            stack_trace,
            CodeEntryAndPosition { code_entry: entry, line_and_column: entry_pos },
        );
    }
}

impl Symbolizer {
    /// Use the InstructionStreamMap to turn the raw addresses recorded in the
    /// sample into code/function names.
    pub unsafe fn SymbolizeTickSample(
        ret: *mut Symbolizer_SymbolizedSample,
        this: *mut Self,
        sample: *const TickSample,
    ) {
        let mut stack_trace = ProfileStackTrace::new();
        let _stack_trace = rt::guard(&raw mut stack_trace);
        // Conservatively reserve space for stack frames + pc + function + vm-state.
        // There could in fact be more of them because of inlined entries.
        ProfileStackTrace::__Cr_reserve_usize_4df19(
            &raw mut stack_trace,
            ((*sample).frames_count as i32).wrapping_add(3) as usize,
        );
        // The ProfileNode knows nothing about all versions of generated code for
        // the same JS function. The position information associated with
        // the latest version of generated code is used to find a source position
        // for a JS function. Then, the detected source position is passed to
        // ProfileNode to increase the tick count for this source position.
        let mut first_js_frame = CodeEntryAndPosition {
            code_entry: std::ptr::null_mut::<CodeEntry>(),
            line_and_column: LineAndColumn {
                line: CpuProfileNode::kNoLineNumberInfo,
                column: CpuProfileNode::kNoColumnNumberInfo,
            },
        };
        if !(*sample).pc.is_null() {
            if (*sample).has_external_callback && IsExternal((*sample).state) {
                // Don't use PC when in external callback code, as it can point
                // inside a callback's code, and we will erroneously report
                // that a callback calls itself.
                ProfileStackTrace::__Cr_push_back_T_780bf(
                    &raw mut stack_trace,
                    CodeEntryAndPosition {
                        code_entry: Self::FindEntry(
                            this,
                            *(*sample).external_callback_entry() as usize,
                            std::ptr::null_mut::<usize>(),
                        ),
                        line_and_column: LineAndColumn {
                            line: CpuProfileNode::kNoLineNumberInfo,
                            column: CpuProfileNode::kNoColumnNumberInfo,
                        },
                    },
                );
            } else {
                let mut attributed_pc = (*sample).pc as usize;
                let mut pc_entry_instruction_start = kNullAddress;
                let mut pc_entry = Self::FindEntry(this, attributed_pc, &raw mut pc_entry_instruction_start);
                // If there is no pc_entry, we're likely in native code. Find out if the
                // top of the stack (the return address) was pointing inside a JS
                // function, meaning that we have encountered a frameless invocation.
                if pc_entry.is_null() && !(*sample).has_external_callback {
                    attributed_pc = (*sample).tos as usize;
                    pc_entry = Self::FindEntry(this, attributed_pc, &raw mut pc_entry_instruction_start);
                }
                // If pc is in the function code before it set up stack frame or after the
                // frame was destroyed, StackFrameIteratorForProfiler incorrectly thinks
                // that ebp contains the return address of the current function and skips
                // the caller's frame. Check for this case and just skip such samples.
                if !pc_entry.is_null() {
                    let pc_offset = attributed_pc.wrapping_sub(pc_entry_instruction_start) as i32;
                    // TODO(petermarshall): pc_offset can still be negative in some cases.
                    UnwindInlineStack(pc_entry, pc_offset, &raw mut stack_trace, &raw mut first_js_frame);
                    if CodeEntry::builtin(pc_entry) == builtin::FunctionPrototypeApply
                        || CodeEntry::builtin(pc_entry) == builtin::FunctionPrototypeCall
                    {
                        // When current function is either the Function.prototype.apply or the
                        // Function.prototype.call builtin the top frame is either frame of
                        // the calling JS function or internal frame.
                        // In the latter case we know the caller for sure but in the
                        // former case we don't so we simply replace the frame with
                        // 'unresolved' entry.
                        if !(*sample).has_external_callback {
                            ProfilerStats::AddReason(ProfilerStats::Instance(), ProfilerStats::kInCallOrApply);
                            ProfileStackTrace::__Cr_push_back_T_780bf(
                                &raw mut stack_trace,
                                CodeEntryAndPosition {
                                    code_entry: CodeEntry::unresolved_entry(),
                                    line_and_column: LineAndColumn {
                                        line: CpuProfileNode::kNoLineNumberInfo,
                                        column: CpuProfileNode::kNoColumnNumberInfo,
                                    },
                                },
                            );
                        }
                    }
                }
            }
            let mut i: u32 = 0;
            while i < (*sample).frames_count as u32 {
                let stack_pos = *(&raw const (*sample).stack as *const *mut rt::c_void).offset(i as isize) as usize;
                let mut instruction_start = kNullAddress;
                let entry = Self::FindEntry(this, stack_pos, &raw mut instruction_start);
                if !entry.is_null() {
                    let pc_offset = stack_pos.wrapping_sub(instruction_start) as i32;
                    // TODO(petermarshall): pc_offset can still be negative in some cases.
                    UnwindInlineStack(entry, pc_offset, &raw mut stack_trace, &raw mut first_js_frame);
                } else {
                    ProfileStackTrace::__Cr_push_back_T_780bf(
                        &raw mut stack_trace,
                        CodeEntryAndPosition {
                            code_entry: entry,
                            line_and_column: LineAndColumn {
                                line: CpuProfileNode::kNoLineNumberInfo,
                                column: CpuProfileNode::kNoColumnNumberInfo,
                            },
                        },
                    );
                }
                i = i.wrapping_add(1);
            }
        }
        if (*v8_flags.p()).prof_browser_mode.to_bool() {
            let mut no_symbolized_entries = true;
            for e in rt::values(
                ProfileStackTrace::begin(&raw mut stack_trace).__i_,
                ProfileStackTrace::end(&raw mut stack_trace).__i_,
            ) {
                if !e.code_entry.is_null() {
                    no_symbolized_entries = false;
                    break;
                }
            }
            // If no frames were symbolized, put the VM state entry in.
            if no_symbolized_entries {
                if (*sample).pc.is_null() {
                    ProfilerStats::AddReason(ProfilerStats::Instance(), ProfilerStats::kNullPC);
                } else {
                    ProfilerStats::AddReason(ProfilerStats::Instance(), ProfilerStats::kNoSymbolizedFrames);
                }
                ProfileStackTrace::__Cr_push_back_T_780bf(
                    &raw mut stack_trace,
                    CodeEntryAndPosition {
                        code_entry: EntryForVMState((*sample).state),
                        line_and_column: LineAndColumn {
                            line: CpuProfileNode::kNoLineNumberInfo,
                            column: CpuProfileNode::kNoColumnNumberInfo,
                        },
                    },
                );
            }
        }
        // Resolve the source position for the first JS frame.
        let mut src_pos = first_js_frame.line_and_column;
        if !first_js_frame.code_entry.is_null() && src_pos.line == CpuProfileNode::kNoLineNumberInfo {
            src_pos = CodeEntry::line_and_column(first_js_frame.code_entry);
        }
        ProfileStackTrace::__Cr_ctor_T_b7b0f(&raw mut (*ret).stack_trace, &raw const stack_trace);
        (*ret).src_pos = src_pos;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Symbolizer {
    pub code_map_: *mut InstructionStreamMap,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Symbolizer_SymbolizedSample {
    pub stack_trace: ProfileStackTrace,
    pub src_pos: LineAndColumn,
}

impl rt::Destroy for Symbolizer_SymbolizedSample {
    #[inline(always)]
    unsafe fn destroy(this: *mut Symbolizer_SymbolizedSample) { Symbolizer_SymbolizedSample::dtor(this) }
}

impl Symbolizer_SymbolizedSample {
    #[cfg(feature = "cctest")]
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        ProfileStackTrace::__Cr_op_assign_T_3184f(&raw mut (*this).stack_trace, &raw mut (*p1).stack_trace);
        (*this).src_pos = (*p1).src_pos;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ProfileStackTrace::__Cr_dtor_6810b(&raw mut (*this).stack_trace); }
}

impl Symbolizer {
    #[inline]
    pub unsafe fn instruction_stream_map(this: *mut Self) -> *mut InstructionStreamMap { (*this).code_map_ }
}
