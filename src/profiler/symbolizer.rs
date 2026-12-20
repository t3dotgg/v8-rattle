// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/profiler/symbolizer.cc, src/profiler/symbolizer.h

use crate::builtin_definitions::builtin;
use crate::include::v8_internal::NULL_ADDRESS;
use crate::include::v8_profiler::CpuProfileNode;
use crate::include::v8_unwinder::{StateTag, is_external};
use crate::lib::vector::VectorCodeEntryAndPosition;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::profiler::profile_generator::{CodeEntry, CodeEntryAndPosition, InstructionStreamMap, LineAndColumn};
use crate::src::profiler::profiler_stats::{ProfilerStats, ProfilerStatsReason};
use crate::src::profiler::tick_sample::TickSample;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Symbolizer {
    pub code_map: *mut InstructionStreamMap,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SymbolizedSample {
    pub stack_trace: VectorCodeEntryAndPosition,
    pub src_pos: LineAndColumn,
}

impl rt::Destroy for SymbolizedSample {
    #[inline(always)]
    unsafe fn destroy(this: *mut SymbolizedSample) { SymbolizedSample::destroy(this) }
}

impl SymbolizedSample {
    #[cfg(feature = "cctest")]
    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        VectorCodeEntryAndPosition::assign_move(&raw mut (*this).stack_trace, &raw mut (*p1).stack_trace);
        (*this).src_pos = (*p1).src_pos;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VectorCodeEntryAndPosition::destroy(&raw mut (*this).stack_trace); }
}

impl Symbolizer {
    #[inline]
    pub unsafe fn instruction_stream_map(this: *mut Self) -> *mut InstructionStreamMap { (*this).code_map }

    pub unsafe fn construct(this: *mut Self, instruction_stream_map: *mut InstructionStreamMap) {
        (*this).code_map = instruction_stream_map;
    }

    pub unsafe fn find_entry(this: *mut Self, address: usize, out_instruction_start: *mut usize) -> *mut CodeEntry {
        InstructionStreamMap::find_entry((*this).code_map, address, out_instruction_start)
    }
}

pub unsafe fn entry_for_vm_state(tag: StateTag) -> *mut CodeEntry {
    match tag {
        StateTag::GC => CodeEntry::gc_entry(),
        // DOM events handlers are reported as OTHER / EXTERNAL entries.
        // To avoid confusing people, let's put all these entries into
        // one bucket.
        StateTag::JS
        | StateTag::PARSER
        | StateTag::COMPILER
        | StateTag::BYTECODE_COMPILER
        | StateTag::ATOMICS_WAIT
        | StateTag::OTHER
        | StateTag::IDLE_EXTERNAL
        | StateTag::EXTERNAL
        | StateTag::LOGGING => CodeEntry::program_entry(),
        StateTag::IDLE => CodeEntry::idle_entry(),
    }
}

pub unsafe fn unwind_inline_stack(
    entry: *mut CodeEntry,
    pc_offset: i32,
    stack_trace: *mut VectorCodeEntryAndPosition,
    first_js_frame: *mut CodeEntryAndPosition,
) {
    let entry_pos = CodeEntry::get_source_position(entry, pc_offset);
    let inline_stack = CodeEntry::get_inline_stack(entry, pc_offset);
    // Update the first JS frame if we haven't recorded a JS entry yet.
    if (*first_js_frame).code_entry.is_null() {
        (*first_js_frame).code_entry = entry;
        (*first_js_frame).line_and_column = entry_pos;
    }
    if !inline_stack.is_null() {
        let topmost_frame_index = VectorCodeEntryAndPosition::size(stack_trace);
        for inline_stack_entry in rt::values(
            VectorCodeEntryAndPosition::begin_const(inline_stack).__i,
            VectorCodeEntryAndPosition::end_const(inline_stack).__i,
        ) {
            VectorCodeEntryAndPosition::push_back(stack_trace, inline_stack_entry);
        }
        // This is a bit of a messy hack. The position for the most-inlined
        // frame (the function at the end of the chain of function calls) has
        // the wrong position in inline_stack. The actual position in
        // this function is stored in the SourcePositionTable in entry. We fix
        // up the position for the most-inlined frame here.
        // TODO(petermarshall): Remove this and use a tree with a node per
        // inlining_id.
        (*VectorCodeEntryAndPosition::index(stack_trace, topmost_frame_index)).line_and_column = entry_pos;
    } else {
        VectorCodeEntryAndPosition::push_back_move_move(
            stack_trace,
            CodeEntryAndPosition { code_entry: entry, line_and_column: entry_pos },
        );
    }
}

impl Symbolizer {
    /// Use the InstructionStreamMap to turn the raw addresses recorded in the
    /// sample into code/function names.
    pub unsafe fn symbolize_tick_sample(ret: *mut SymbolizedSample, this: *mut Self, sample: *const TickSample) {
        rt::scoped!(VectorCodeEntryAndPosition, stack_trace = VectorCodeEntryAndPosition::new());
        // Conservatively reserve space for stack frames + pc + function + vm-state.
        // There could in fact be more of them because of inlined entries.
        VectorCodeEntryAndPosition::reserve(&raw mut stack_trace, ((*sample).frames_count as i32 + 3) as usize);
        // The ProfileNode knows nothing about all versions of generated code for
        // the same JS function. The position information associated with
        // the latest version of generated code is used to find a source position
        // for a JS function. Then, the detected source position is passed to
        // ProfileNode to increase the tick count for this source position.
        let mut first_js_frame = CodeEntryAndPosition {
            code_entry: std::ptr::null_mut::<CodeEntry>(),
            line_and_column: LineAndColumn {
                line: CpuProfileNode::NO_LINE_NUMBER_INFO,
                column: CpuProfileNode::NO_COLUMN_NUMBER_INFO,
            },
        };
        if !(*sample).pc.is_null() {
            if (*sample).has_external_callback && is_external((*sample).state) {
                // Don't use PC when in external callback code, as it can point
                // inside a callback's code, and we will erroneously report
                // that a callback calls itself.
                VectorCodeEntryAndPosition::push_back_move_move(
                    &raw mut stack_trace,
                    CodeEntryAndPosition {
                        code_entry: Self::find_entry(
                            this,
                            *(*sample).external_callback_entry() as usize,
                            std::ptr::null_mut::<usize>(),
                        ),
                        line_and_column: LineAndColumn {
                            line: CpuProfileNode::NO_LINE_NUMBER_INFO,
                            column: CpuProfileNode::NO_COLUMN_NUMBER_INFO,
                        },
                    },
                );
            } else {
                let mut attributed_pc = (*sample).pc as usize;
                let mut pc_entry_instruction_start = NULL_ADDRESS;
                let mut pc_entry = Self::find_entry(this, attributed_pc, &raw mut pc_entry_instruction_start);
                // If there is no pc_entry, we're likely in native code. Find out if the
                // top of the stack (the return address) was pointing inside a JS
                // function, meaning that we have encountered a frameless invocation.
                if pc_entry.is_null() && !(*sample).has_external_callback {
                    attributed_pc = (*sample).tos as usize;
                    pc_entry = Self::find_entry(this, attributed_pc, &raw mut pc_entry_instruction_start);
                }
                // If pc is in the function code before it set up stack frame or after the
                // frame was destroyed, StackFrameIteratorForProfiler incorrectly thinks
                // that ebp contains the return address of the current function and skips
                // the caller's frame. Check for this case and just skip such samples.
                if !pc_entry.is_null() {
                    let pc_offset = attributed_pc.wrapping_sub(pc_entry_instruction_start) as i32;
                    // TODO(petermarshall): pc_offset can still be negative in some cases.
                    unwind_inline_stack(pc_entry, pc_offset, &raw mut stack_trace, &raw mut first_js_frame);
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
                            ProfilerStats::add_reason(ProfilerStats::instance(), ProfilerStatsReason::InCallOrApply);
                            VectorCodeEntryAndPosition::push_back_move_move(
                                &raw mut stack_trace,
                                CodeEntryAndPosition {
                                    code_entry: CodeEntry::unresolved_entry(),
                                    line_and_column: LineAndColumn {
                                        line: CpuProfileNode::NO_LINE_NUMBER_INFO,
                                        column: CpuProfileNode::NO_COLUMN_NUMBER_INFO,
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
                let mut instruction_start = NULL_ADDRESS;
                let entry = Self::find_entry(this, stack_pos, &raw mut instruction_start);
                if !entry.is_null() {
                    let pc_offset = stack_pos.wrapping_sub(instruction_start) as i32;
                    // TODO(petermarshall): pc_offset can still be negative in some cases.
                    unwind_inline_stack(entry, pc_offset, &raw mut stack_trace, &raw mut first_js_frame);
                } else {
                    VectorCodeEntryAndPosition::push_back_move_move(
                        &raw mut stack_trace,
                        CodeEntryAndPosition {
                            code_entry: entry,
                            line_and_column: LineAndColumn {
                                line: CpuProfileNode::NO_LINE_NUMBER_INFO,
                                column: CpuProfileNode::NO_COLUMN_NUMBER_INFO,
                            },
                        },
                    );
                }
                i += 1;
            }
        }
        if (*V8_FLAGS.p()).prof_browser_mode.to_bool() {
            let mut no_symbolized_entries = true;
            for e in rt::values(
                VectorCodeEntryAndPosition::begin(&raw mut stack_trace).__i,
                VectorCodeEntryAndPosition::end(&raw mut stack_trace).__i,
            ) {
                if !e.code_entry.is_null() {
                    no_symbolized_entries = false;
                    break;
                }
            }
            // If no frames were symbolized, put the VM state entry in.
            if no_symbolized_entries {
                if (*sample).pc.is_null() {
                    ProfilerStats::add_reason(ProfilerStats::instance(), ProfilerStatsReason::NullPC);
                } else {
                    ProfilerStats::add_reason(ProfilerStats::instance(), ProfilerStatsReason::NoSymbolizedFrames);
                }
                VectorCodeEntryAndPosition::push_back_move_move(
                    &raw mut stack_trace,
                    CodeEntryAndPosition {
                        code_entry: entry_for_vm_state((*sample).state),
                        line_and_column: LineAndColumn {
                            line: CpuProfileNode::NO_LINE_NUMBER_INFO,
                            column: CpuProfileNode::NO_COLUMN_NUMBER_INFO,
                        },
                    },
                );
            }
        }
        // Resolve the source position for the first JS frame.
        let mut src_pos = first_js_frame.line_and_column;
        if !first_js_frame.code_entry.is_null() && src_pos.line == CpuProfileNode::NO_LINE_NUMBER_INFO {
            src_pos = CodeEntry::line_and_column(first_js_frame.code_entry);
        }
        VectorCodeEntryAndPosition::construct_copy(&raw mut (*ret).stack_trace, &raw const stack_trace);
        (*ret).src_pos = src_pos;
    }
}
