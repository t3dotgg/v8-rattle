// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/profiler/symbolizer.cc, src/profiler/symbolizer.h

use crate::builtin_definitions::builtin;
use crate::include::v8_internal::NULL_ADDRESS;
use crate::include::v8_profiler::CpuProfileNode;
use crate::include::v8_unwinder::{StateTag, is_external};
use crate::lib::vector::ProfileStackTrace;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::profiler::profile_generator::{CodeEntry, CodeEntryAndPosition, InstructionStreamMap, LineAndColumn};
use crate::src::profiler::profiler_stats::{ProfilerStats, ProfilerStatsReason};
use crate::src::profiler::tick_sample::TickSample;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Symbolizer {
    pub code_map: Ptr<InstructionStreamMap>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SymbolizedSample {
    pub stack_trace: ProfileStackTrace,
    pub src_pos: LineAndColumn,
}

impl rt::Destroy for SymbolizedSample {
    #[inline(always)]
    unsafe fn destroy(this: *mut SymbolizedSample) { SymbolizedSample::destroy(&*this) }
}

impl SymbolizedSample {
    #[cfg(feature = "cctest")]
    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.stack_trace.assign_move(other.stack_trace.p());
        self.m().src_pos = other.src_pos;
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.stack_trace.destroy(); }
}

impl Symbolizer {
    #[inline]
    pub unsafe fn instruction_stream_map(&self) -> Ptr<InstructionStreamMap> { self.code_map }

    pub unsafe fn construct(&self, instruction_stream_map: Ptr<InstructionStreamMap>) {
        self.m().code_map = instruction_stream_map;
    }

    pub unsafe fn find_entry(&self, address: usize, out_instruction_start: Ptr<usize>) -> Ptr<CodeEntry> {
        self.code_map.find_entry(address, out_instruction_start)
    }
}

pub unsafe fn entry_for_vm_state(tag: StateTag) -> Ptr<CodeEntry> {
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
    entry: Ptr<CodeEntry>,
    pc_offset: i32,
    stack_trace: Ptr<ProfileStackTrace>,
    first_js_frame: Ptr<CodeEntryAndPosition>,
) {
    let entry_pos = entry.get_source_position(pc_offset);
    let inline_stack = entry.get_inline_stack(pc_offset);
    // Update the first JS frame if we haven't recorded a JS entry yet.
    if first_js_frame.code_entry.is_null() {
        first_js_frame.m().code_entry = entry;
        first_js_frame.m().line_and_column = entry_pos;
    }
    if !inline_stack.is_null() {
        // DCHECK(!inline_stack->empty());
        let topmost_frame_index = stack_trace.size();
        for inline_stack_entry in rt::values(inline_stack.begin().__i, inline_stack.end().__i) {
            stack_trace.push_back_copy(inline_stack_entry);
        }
        // This is a bit of a messy hack. The position for the most-inlined
        // frame (the function at the end of the chain of function calls) has
        // the wrong position in inline_stack. The actual position in
        // this function is stored in the SourcePositionTable in entry. We fix
        // up the position for the most-inlined frame here.
        // TODO(petermarshall): Remove this and use a tree with a node per
        // inlining_id.
        stack_trace.index_mut(topmost_frame_index).m().line_and_column = entry_pos;
    } else {
        stack_trace.push_back_move(CodeEntryAndPosition { code_entry: entry, line_and_column: entry_pos });
    }
}

impl Symbolizer {
    /// Use the InstructionStreamMap to turn the raw addresses recorded in the
    /// sample into code/function names.
    pub unsafe fn symbolize_tick_sample(&self, ret: Ptr<SymbolizedSample>, sample: Ptr<TickSample>) {
        rt::scoped!(ProfileStackTrace, stack_trace = ProfileStackTrace::new());
        // Conservatively reserve space for stack frames + pc + function + vm-state.
        // There could in fact be more of them because of inlined entries.
        stack_trace.reserve((sample.frames_count as i32 + 3) as usize);
        // The ProfileNode knows nothing about all versions of generated code for
        // the same JS function. The position information associated with
        // the latest version of generated code is used to find a source position
        // for a JS function. Then, the detected source position is passed to
        // ProfileNode to increase the tick count for this source position.
        let mut first_js_frame = CodeEntryAndPosition {
            code_entry: Ptr::null(),
            line_and_column: LineAndColumn {
                line: CpuProfileNode::NO_LINE_NUMBER_INFO,
                column: CpuProfileNode::NO_COLUMN_NUMBER_INFO,
            },
        };
        if !sample.pc.is_null() {
            if sample.has_external_callback && is_external(sample.state) {
                // Don't use PC when in external callback code, as it can point
                // inside a callback's code, and we will erroneously report
                // that a callback calls itself.
                stack_trace.push_back_move(CodeEntryAndPosition {
                    code_entry: self.find_entry((*sample.external_callback_entry()).raw() as usize, Ptr::null()),
                    line_and_column: LineAndColumn {
                        line: CpuProfileNode::NO_LINE_NUMBER_INFO,
                        column: CpuProfileNode::NO_COLUMN_NUMBER_INFO,
                    },
                });
            } else {
                let mut attributed_pc = sample.pc.raw() as usize;
                let mut pc_entry_instruction_start = NULL_ADDRESS;
                let mut pc_entry = self.find_entry(attributed_pc, pc_entry_instruction_start.p());
                // If there is no pc_entry, we're likely in native code. Find out if the
                // top of the stack (the return address) was pointing inside a JS
                // function, meaning that we have encountered a frameless invocation.
                if pc_entry.is_null() && !sample.has_external_callback {
                    attributed_pc = sample.tos.raw() as usize;
                    pc_entry = self.find_entry(attributed_pc, pc_entry_instruction_start.p());
                }
                // If pc is in the function code before it set up stack frame or after the
                // frame was destroyed, StackFrameIteratorForProfiler incorrectly thinks
                // that ebp contains the return address of the current function and skips
                // the caller's frame. Check for this case and just skip such samples.
                if !pc_entry.is_null() {
                    let pc_offset = attributed_pc.wrapping_sub(pc_entry_instruction_start) as i32;
                    // TODO(petermarshall): pc_offset can still be negative in some cases.
                    unwind_inline_stack(pc_entry, pc_offset, stack_trace.p(), first_js_frame.p());
                    if pc_entry.builtin() == builtin::FunctionPrototypeApply
                        || pc_entry.builtin() == builtin::FunctionPrototypeCall
                    {
                        // When current function is either the Function.prototype.apply or the
                        // Function.prototype.call builtin the top frame is either frame of
                        // the calling JS function or internal frame.
                        // In the latter case we know the caller for sure but in the
                        // former case we don't so we simply replace the frame with
                        // 'unresolved' entry.
                        if !sample.has_external_callback {
                            ProfilerStats::instance().add_reason(ProfilerStatsReason::InCallOrApply);
                            stack_trace.push_back_move(CodeEntryAndPosition {
                                code_entry: CodeEntry::unresolved_entry(),
                                line_and_column: LineAndColumn {
                                    line: CpuProfileNode::NO_LINE_NUMBER_INFO,
                                    column: CpuProfileNode::NO_COLUMN_NUMBER_INFO,
                                },
                            });
                        }
                    }
                }
            }
            let mut i: u32 = 0;
            while i < sample.frames_count as u32 {
                let stack_pos = (*sample.stack.p().cast::<Ptr<rt::c_void>>().offset(i as isize)).raw() as usize;
                let mut instruction_start = NULL_ADDRESS;
                let entry = self.find_entry(stack_pos, instruction_start.p());
                if !entry.is_null() {
                    let pc_offset = stack_pos.wrapping_sub(instruction_start) as i32;
                    // TODO(petermarshall): pc_offset can still be negative in some cases.
                    unwind_inline_stack(entry, pc_offset, stack_trace.p(), first_js_frame.p());
                } else {
                    stack_trace.push_back_move(CodeEntryAndPosition {
                        code_entry: entry,
                        line_and_column: LineAndColumn {
                            line: CpuProfileNode::NO_LINE_NUMBER_INFO,
                            column: CpuProfileNode::NO_COLUMN_NUMBER_INFO,
                        },
                    });
                }
                i += 1;
            }
        }
        if V8_FLAGS.prof_browser_mode.to_value() {
            let mut no_symbolized_entries = true;
            for e in rt::values(stack_trace.begin_mut().__i, stack_trace.end_mut().__i) {
                if !e.code_entry.is_null() {
                    no_symbolized_entries = false;
                    break;
                }
            }
            // If no frames were symbolized, put the VM state entry in.
            if no_symbolized_entries {
                if sample.pc.is_null() {
                    ProfilerStats::instance().add_reason(ProfilerStatsReason::NullPC);
                } else {
                    ProfilerStats::instance().add_reason(ProfilerStatsReason::NoSymbolizedFrames);
                }
                stack_trace.push_back_move(CodeEntryAndPosition {
                    code_entry: entry_for_vm_state(sample.state),
                    line_and_column: LineAndColumn {
                        line: CpuProfileNode::NO_LINE_NUMBER_INFO,
                        column: CpuProfileNode::NO_COLUMN_NUMBER_INFO,
                    },
                });
            }
        }
        // Resolve the source position for the first JS frame.
        let mut src_pos = first_js_frame.line_and_column;
        if !first_js_frame.code_entry.is_null() && src_pos.line == CpuProfileNode::NO_LINE_NUMBER_INFO {
            src_pos = first_js_frame.code_entry.line_and_column();
        }
        *ret.m() = SymbolizedSample { stack_trace: ProfileStackTrace::new_copy(stack_trace.p()), src_pos };
    }
}
