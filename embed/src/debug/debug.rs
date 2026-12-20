// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/debug/debug.cc, src/debug/debug.h
// What libv8.so has in another form than src/debug/debug.rs, or alone.

use super::*;

impl Debug {
    pub unsafe fn on_exception(
        this: *mut Self,
        exception: DirectHandle<Object>,
        promise: MaybeDirectHandle<JSPromise>,
        exception_type: ExceptionType,
        is_stack_overflow: bool,
    ) {
        // Do not trigger exception event on stack overflow. We cannot perform
        // anything useful for debugging in that situation.
        if is_stack_overflow {
            return;
        }
        // Return if the event has nowhere to go.
        if (*this).debug_delegate.is_null() {
            return;
        }
        // Return if we are not interested in exception events.
        if !(*this).break_on_caught_exception && !(*this).break_on_uncaught_exception {
            return;
        }
        let _scope = rt::scoped(HandleScope::new((*this).isolate));
        let mut all_frames_ignored = true;
        let mut is_debuggable = false;
        let uncaught: bool = {
            rt::temp!(t, function<*const __policy_storage, *mut PromiseHandler>);
            !Isolate::walk_call_stack_and_promise_tree((*this).isolate, promise, {
                function::<*const __policy_storage, *mut PromiseHandler>::construct::<OnExceptionClosure>(
                    t.p(),
                    OnExceptionClosure {
                        this_: this,
                        all_frames_ignored: &raw mut all_frames_ignored,
                        is_debuggable: &raw mut is_debuggable,
                    },
                );
                t.live()
            })
        };
        if all_frames_ignored || !is_debuggable {
            return;
        }
        if !uncaught {
            if !(*this).break_on_caught_exception {
                return;
            }
        } else if !(*this).break_on_uncaught_exception {
            return;
        }
        {
            rt::local!(it = StackFrameIterator::construct((*this).isolate));
            'outer: while !StackFrameIteratorBase::done(it as *const StackFrameIteratorBase) {
                'next: {
                    if StackFrame::is_javascript(StackFrameIterator::frame(it)) {
                        let frame = JavaScriptFrame::cast(StackFrameIterator::frame(it));
                        rt::local!(summaries, FrameSummaries);
                        CommonFrameWithJSLinkage::dyn_summarize(
                            summaries,
                            frame as *const CommonFrameWithJSLinkage,
                            AllowAllocation::new(true),
                        );
                        let _summaries = rt::guard(summaries);
                        if FrameSummaries::size(summaries) == 0 {
                            break 'next;
                        }
                        let summary = <SmallVector<FrameSummary, 3>>::back_mut(&raw mut (*summaries).frames);
                        let shared = DirectHandle::<SharedFunctionInfo>::with_object(
                            JSFunction::shared(
                                JavaScriptFrameSummary::function(FrameSummary::as_java_script(summary)).arrow().arrow(),
                            ),
                            (*this).isolate,
                        );
                        if SharedFunctionInfo::is_subject_to_debugging(shared.arrow().arrow().arrow()) {
                            let mut debug_info = Handle::<DebugInfo>::new();
                            rt::scoped!(vector<BreakLocation, allocator<BreakLocation>>, break_locations = vector::<BreakLocation, allocator<BreakLocation>>::new());
                            if to_handle(
                                (*this).isolate,
                                Self::try_get_debug_info(this, shared.deref()),
                                &raw mut debug_info,
                            ) && DebugInfo::has_break_info(debug_info.arrow().arrow())
                            {
                                // Enter the debugger.
                                rt::object!(debug_scope = DebugScope::construct(this));
                                BreakLocation::all_at_current_statement(debug_info, frame, &raw mut break_locations);
                            }
                            if Self::is_muted_at_any_break_location(this, shared, &raw const break_locations) {
                                return;
                            }
                            // Stop at first debuggable function
                            break 'outer;
                        }
                    } else if StackFrame::is_wasm(StackFrameIterator::frame(it)) {
                        let frame = WasmFrame::cast(StackFrameIterator::frame(it)) as *const WasmFrame;
                        let top_wasm_position: i32 = {
                            rt::temp!(t, FrameSummary);
                            FrameSummary::get_innermost(t.p(), frame as *const CommonFrame);
                            WasmFrameSummary::source_position(FrameSummary::as_wasm(t.live()))
                        };
                        if Self::is_muted_at_wasm_location(this, WasmFrame::script(frame), top_wasm_position) {
                            return;
                        }
                        // Wasm is always subject to debugging
                        break 'outer;
                    }
                }
                StackFrameIterator::advance(it);
            }
            if StackFrameIteratorBase::done(it as *const StackFrameIteratorBase) {
                // Do not trigger an event with an empty stack.
                return;
            }
        }
        rt::object!(debug_scope = DebugScope::construct(this));
        let _no_recursive_break = rt::scoped(DisableBreak::new(this, true));
        // An API call inside a restricted API_INTERRUPT (e.g. v8::Script::compile
        // syntax error) can throw with JS frames on the stack and pause here when
        // pause-on-exceptions is active. All optimized JS frames were already
        // lazy-deoptimized above, so re-allow side effects for exception_thrown /
        // pause inspection.
        rt::object!(allow_side_effects = AllowSideEffectsInInterruptHandler::construct_with_isolate((*this).isolate));
        let mut promise_object = DirectHandle::<Object>::new();
        if !promise.to_handle_2::<Object>(&raw mut promise_object) {
            promise_object = DirectHandle::<Object>::from_handle_undefined(FactoryBase::<Factory>::undefined_value(
                Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
            ));
        }
        (*this).thread_local.step_over_enters_functions = false;
        DebugDelegate::dyn_exception_thrown(
            (*this).debug_delegate,
            Utils::to_local::<NativeContext, v8_context::Context>(Isolate::native_context((*this).isolate)),
            Utils::to_local_object(exception),
            Utils::to_local_object(promise_object),
            uncaught,
            exception_type,
        );
    }
}
