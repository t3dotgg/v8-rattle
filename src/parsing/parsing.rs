// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/parsing/parsing.cc

use crate::include::v8_unwinder::StateTag;
use crate::lib::memory::{default_delete, unique_ptr};
use crate::src::base::strong_alias::ReportStatisticsMode;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::vm_state::VMState;
use crate::src::handles::handles::{DirectHandle, Handle_2, direct_handle_tagged};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, NULL_MAYBE_HANDLE};
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::oddball::Undefined;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::string::String;
use crate::src::objects::tagged::Tagged;
use crate::src::objects::union::Union;
use crate::src::parsing::parse_info::ParseInfo;
use crate::src::parsing::parser::Parser;
use crate::src::parsing::scanner::Utf16CharacterStream;
use crate::src::parsing::scanner_character_streams::ScannerStream;
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn maybe_report_statistics(
    info: Ptr<ParseInfo>,
    script: DirectHandle<Script>,
    isolate: Ptr<Isolate>,
    parser: Ptr<Parser>,
    mode: ReportStatisticsMode,
) {
    if *mode.to_ref() {
        parser.update_statistics(isolate, script);
    }
}

pub unsafe fn parse_program_scope_info(
    info: Ptr<ParseInfo>,
    script: DirectHandle<Script>,
    maybe_outer_scope_info: MaybeDirectHandle<ScopeInfo>,
    isolate: Ptr<Isolate>,
    mode: ReportStatisticsMode,
) -> bool {
    rt::dcheck!(info.flags().is_toplevel());
    rt::dcheck!(info.literal().is_null());
    let _state = rt::scoped(VMState::<{ StateTag::PARSER as u16 }>::new(isolate));
    // Create a character stream for the parser.
    let source =
        Handle_2::with_object(cast::<String, Union<String, Undefined>, _, Tagged<String>>(script.source()), isolate);
    rt::scoped!(unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>, stream = unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::with_ptr(ScannerStream::for_(isolate, source)));
    info.set_character_stream(unique_ptr::new_move(stream.p()));
    rt::object!(parser = Parser::construct(isolate.main_thread_local_isolate(), info));
    // Ok to use Isolate here; this function is only called in the main thread.
    rt::dcheck!(parser.parsing_on_main_thread);
    parser.parse_program(isolate, script, info, maybe_outer_scope_info);
    maybe_report_statistics(info, script, isolate, parser, mode);
    !info.literal().is_null()
}

pub unsafe fn parse_program(
    info: Ptr<ParseInfo>,
    script: DirectHandle<Script>,
    isolate: Ptr<Isolate>,
    mode: ReportStatisticsMode,
) -> bool {
    parse_program_scope_info(
        info,
        script,
        MaybeDirectHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
        isolate,
        mode,
    )
}

pub unsafe fn parse_function(
    info: Ptr<ParseInfo>,
    shared_info: DirectHandle<SharedFunctionInfo>,
    isolate: Ptr<Isolate>,
    mode: ReportStatisticsMode,
) -> bool {
    rt::dcheck!(!info.flags().is_toplevel());
    // DCHECK(!shared_info.is_null());
    rt::dcheck!(info.literal().is_null());
    let _state = rt::scoped(VMState::<{ StateTag::PARSER as u16 }>::new(isolate));
    // Create a character stream for the parser.
    let script = <DirectHandle<Script>>::with_object(
        cast::<Script, HeapObject, _, Tagged<Script>>(shared_info.script()),
        isolate,
    );
    let source =
        Handle_2::with_object(cast::<String, Union<String, Undefined>, _, Tagged<String>>(script.source()), isolate);
    let start_pos = shared_info.start_position() as u32;
    let end_pos = shared_info.end_position() as u32;
    if end_pos > source.length() {
        isolate.push_stack_trace_and_die(
            c"shared function end position beyond source length".p(),
            Ptr::new(script.ptr() as *mut rt::c_void),
            Ptr::new(source.ptr() as *mut rt::c_void),
            Ptr::null(),
            Ptr::null(),
            Ptr::null(),
            Ptr::null(),
        );
    }
    rt::scoped!(unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>, stream = unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::with_ptr(ScannerStream::for_with_start_pos(isolate, source, start_pos as i32, end_pos as i32)));
    info.set_character_stream(unique_ptr::new_move(stream.p()));
    rt::object!(parser = Parser::construct(isolate.main_thread_local_isolate(), info));
    // Ok to use Isolate here; this function is only called in the main thread.
    rt::dcheck!(parser.parsing_on_main_thread);
    parser.parse_function(isolate, info, shared_info);
    maybe_report_statistics(info, script, isolate, parser, mode);
    !info.literal().is_null()
}

pub unsafe fn parse_any(
    info: Ptr<ParseInfo>,
    shared_info: DirectHandle<SharedFunctionInfo>,
    isolate: Ptr<Isolate>,
    mode: ReportStatisticsMode,
) -> bool {
    // DCHECK(!shared_info.is_null());
    if info.flags().is_toplevel() {
        let mut maybe_outer_scope_info = MaybeDirectHandle::<ScopeInfo>::new();
        if shared_info.has_outer_scope_info() {
            maybe_outer_scope_info =
                MaybeDirectHandle::from_direct_handle(direct_handle_tagged::<ScopeInfo, _, Handle_2<ScopeInfo>>(
                    shared_info.get_outer_scope_info(),
                    isolate,
                ));
        }
        return parse_program_scope_info(
            info,
            direct_handle_tagged(cast::<Script, HeapObject, _, Tagged<Script>>(shared_info.script()), isolate),
            maybe_outer_scope_info,
            isolate,
            mode,
        );
    }
    parse_function(info, shared_info, isolate, mode)
}
