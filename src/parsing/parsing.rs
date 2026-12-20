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
use crate::src::handles::handles::{DirectHandle, Handle, direct_handle_tagged};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, NULL_MAYBE_HANDLE};
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::oddball::Undefined;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedUnion};
use crate::src::objects::union::Union;
use crate::src::parsing::parse_info::ParseInfo;
use crate::src::parsing::parser::Parser;
use crate::src::parsing::scanner::Utf16CharacterStream;
use crate::src::parsing::scanner_character_streams::ScannerStream;

pub unsafe fn maybe_report_statistics(
    info: *mut ParseInfo,
    script: DirectHandle<Script>,
    isolate: *mut Isolate,
    parser: *mut Parser,
    mode: ReportStatisticsMode,
) {
    if *ReportStatisticsMode::to_bool(&raw const mode) {
        Parser::update_statistics(parser, isolate, script);
    }
}

pub unsafe fn parse_program_scope_info(
    info: *mut ParseInfo,
    script: DirectHandle<Script>,
    maybe_outer_scope_info: MaybeDirectHandle<ScopeInfo>,
    isolate: *mut Isolate,
    mode: ReportStatisticsMode,
) -> bool {
    let _state = rt::scoped(VMState::<{ StateTag::PARSER as u16 }>::new(isolate));
    // Create a character stream for the parser.
    let source = Handle::<String>::with_object(
        cast::<TaggedUnion<Union<String, Undefined>>, Tagged<String>, String, Union<String, Undefined>>(
            Script::source(script.arrow().arrow().arrow()),
        ),
        isolate,
    );
    rt::scoped!(unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>, stream = unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::with_p(ScannerStream::for_(isolate, source)));
    ParseInfo::set_character_stream(
        info,
        unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::new_move(&raw mut stream),
    );
    rt::object!(parser = Parser::construct(Isolate::main_thread_local_isolate(isolate), info));
    // Ok to use Isolate here; this function is only called in the main thread.
    Parser::parse_program(parser, isolate, script, info, maybe_outer_scope_info);
    maybe_report_statistics(info, script, isolate, parser, mode);
    !ParseInfo::literal(info).is_null()
}

pub unsafe fn parse_program(
    info: *mut ParseInfo,
    script: DirectHandle<Script>,
    isolate: *mut Isolate,
    mode: ReportStatisticsMode,
) -> bool {
    parse_program_scope_info(
        info,
        script,
        MaybeDirectHandle::<ScopeInfo>::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
        isolate,
        mode,
    )
}

pub unsafe fn parse_function(
    info: *mut ParseInfo,
    shared_info: DirectHandle<SharedFunctionInfo>,
    isolate: *mut Isolate,
    mode: ReportStatisticsMode,
) -> bool {
    let _state = rt::scoped(VMState::<{ StateTag::PARSER as u16 }>::new(isolate));
    // Create a character stream for the parser.
    let script = DirectHandle::<Script>::with_object(
        cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject>(SharedFunctionInfo::script(
            shared_info.arrow().arrow().arrow(),
        )),
        isolate,
    );
    let source = Handle::<String>::with_object(
        cast::<TaggedUnion<Union<String, Undefined>>, Tagged<String>, String, Union<String, Undefined>>(
            Script::source(script.arrow().arrow().arrow()),
        ),
        isolate,
    );
    let start_pos = SharedFunctionInfo::start_position(shared_info.arrow().arrow().arrow()) as u32;
    let end_pos = SharedFunctionInfo::end_position(shared_info.arrow().arrow().arrow()) as u32;
    if end_pos > String::length(source.arrow().arrow()) {
        Isolate::push_stack_trace_and_die(
            isolate,
            c"shared function end position beyond source length".as_ptr(),
            HeapObject::ptr(script.arrow().arrow().arrow() as *const HeapObject) as *mut rt::c_void,
            HeapObject::ptr(source.arrow().arrow() as *const HeapObject) as *mut rt::c_void,
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
        );
    }
    rt::scoped!(unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>, stream = unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::with_p(ScannerStream::for_with_start_pos(isolate, source, start_pos as i32, end_pos as i32)));
    ParseInfo::set_character_stream(
        info,
        unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::new_move(&raw mut stream),
    );
    rt::object!(parser = Parser::construct(Isolate::main_thread_local_isolate(isolate), info));
    // Ok to use Isolate here; this function is only called in the main thread.
    Parser::parse_function(parser, isolate, info, shared_info);
    maybe_report_statistics(info, script, isolate, parser, mode);
    !ParseInfo::literal(info).is_null()
}

pub unsafe fn parse_any(
    info: *mut ParseInfo,
    shared_info: DirectHandle<SharedFunctionInfo>,
    isolate: *mut Isolate,
    mode: ReportStatisticsMode,
) -> bool {
    if (*ParseInfo::flags(info)).is_toplevel() {
        let mut maybe_outer_scope_info = MaybeDirectHandle::<ScopeInfo>::new();
        if SharedFunctionInfo::has_outer_scope_info(shared_info.arrow().arrow().arrow()) {
            maybe_outer_scope_info = MaybeDirectHandle::<ScopeInfo>::from_direct_handle(direct_handle_tagged::<
                Tagged<ScopeInfo>,
                ScopeInfo,
            >(
                SharedFunctionInfo::get_outer_scope_info(shared_info.arrow().arrow().arrow()),
                isolate,
            ));
        }
        return parse_program_scope_info(
            info,
            direct_handle_tagged::<Tagged<Script>, Script>(
                cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject>(SharedFunctionInfo::script(
                    shared_info.arrow().arrow().arrow(),
                )),
                isolate,
            ),
            maybe_outer_scope_info,
            isolate,
            mode,
        );
    }
    parse_function(info, shared_info, isolate, mode)
}
