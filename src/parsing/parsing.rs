// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/parsing/parsing.cc

use crate::include::v8_source_location::SourceLocation;
use crate::src::base::strong_alias::ReportStatisticsMode;
use crate::src::copies::lib::__memory::unique_ptr::unique_ptr_Utf16CharacterStream;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::vm_state::VMState_2;
use crate::src::handles::handles::{
    DirectHandle_Script, DirectHandle_SharedFunctionInfo, Handle_String_, direct_handle_ScopeInfo,
    direct_handle_Script_Tagged_Script_Isolate_ptr_140,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle_ScopeInfo, kNullMaybeHandle};
use crate::src::objects::casting::{Cast_Script_HeapObject_Tagged, Cast_String__c240};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::string::String_;
use crate::src::parsing::parse_info::ParseInfo;
use crate::src::parsing::parser::Parser;
use crate::src::parsing::scanner_character_streams::ScannerStream;

pub unsafe fn MaybeReportStatistics(
    info: *mut ParseInfo,
    script: DirectHandle_Script,
    isolate: *mut Isolate,
    parser: *mut Parser,
    mode: ReportStatisticsMode,
) {
    if *ReportStatisticsMode::to_bool_ref(&raw const mode) {
        Parser::UpdateStatistics(parser, isolate, script);
    }
}

pub unsafe fn ParseProgram_MaybeDirectHandle_ScopeInfo(
    info: *mut ParseInfo,
    script: DirectHandle_Script,
    maybe_outer_scope_info: MaybeDirectHandle_ScopeInfo,
    isolate: *mut Isolate,
    mode: ReportStatisticsMode,
) -> bool {
    let _state = rt::scoped(VMState_2::new(isolate));
    // Create a character stream for the parser.
    let source = Handle_String_::new_Tagged_String__Isolate_ptr(
        Cast_String__c240(Script::source(script.op_arrow().op_arrow().op_arrow()), SourceLocation::CurrentIfDebug()),
        isolate,
    );
    let mut stream = unique_ptr_Utf16CharacterStream::new_9969(ScannerStream::For(isolate, source));
    let _stream = rt::guard(&raw mut stream);
    ParseInfo::set_character_stream(info, unique_ptr_Utf16CharacterStream::new(&raw mut stream));
    rt::large!(parser, Parser);
    Parser::ctor(parser, Isolate::main_thread_local_isolate(isolate), info);
    let _parser = rt::guard(parser);
    Parser::ParseProgram(parser, isolate, script, info, maybe_outer_scope_info);
    MaybeReportStatistics(info, script, isolate, parser, mode);
    !ParseInfo::literal(info).is_null()
}

pub unsafe fn ParseProgram(
    info: *mut ParseInfo,
    script: DirectHandle_Script,
    isolate: *mut Isolate,
    mode: ReportStatisticsMode,
) -> bool {
    ParseProgram_MaybeDirectHandle_ScopeInfo(
        info,
        script,
        MaybeDirectHandle_ScopeInfo::new_NullMaybeHandleType(kNullMaybeHandle),
        isolate,
        mode,
    )
}

pub unsafe fn ParseFunction(
    info: *mut ParseInfo,
    shared_info: DirectHandle_SharedFunctionInfo,
    isolate: *mut Isolate,
    mode: ReportStatisticsMode,
) -> bool {
    let _state = rt::scoped(VMState_2::new(isolate));
    // Create a character stream for the parser.
    let script = DirectHandle_Script::new_Tagged_Script_Isolate_ptr(
        Cast_Script_HeapObject_Tagged(
            SharedFunctionInfo::script(shared_info.op_arrow().op_arrow().op_arrow()),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    let source = Handle_String_::new_Tagged_String__Isolate_ptr(
        Cast_String__c240(Script::source(script.op_arrow().op_arrow().op_arrow()), SourceLocation::CurrentIfDebug()),
        isolate,
    );
    let start_pos = SharedFunctionInfo::StartPosition(shared_info.op_arrow().op_arrow().op_arrow()) as u32;
    let end_pos = SharedFunctionInfo::EndPosition(shared_info.op_arrow().op_arrow().op_arrow()) as u32;
    if end_pos > String_::length(source.op_arrow().op_arrow()) {
        Isolate::PushStackTraceAndDie(
            isolate,
            c"shared function end position beyond source length".as_ptr(),
            HeapObject::ptr(script.op_arrow().op_arrow().op_arrow() as *const HeapObject) as *mut rt::c_void,
            HeapObject::ptr(&raw const (*source.op_arrow().op_arrow()).base.base.base) as *mut rt::c_void,
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
        );
    }
    let mut stream = unique_ptr_Utf16CharacterStream::new_9969(ScannerStream::For_i32(
        isolate,
        source,
        start_pos as i32,
        end_pos as i32,
    ));
    let _stream = rt::guard(&raw mut stream);
    ParseInfo::set_character_stream(info, unique_ptr_Utf16CharacterStream::new(&raw mut stream));
    rt::large!(parser, Parser);
    Parser::ctor(parser, Isolate::main_thread_local_isolate(isolate), info);
    let _parser = rt::guard(parser);
    Parser::ParseFunction(parser, isolate, info, shared_info);
    MaybeReportStatistics(info, script, isolate, parser, mode);
    !ParseInfo::literal(info).is_null()
}

pub unsafe fn ParseAny(
    info: *mut ParseInfo,
    shared_info: DirectHandle_SharedFunctionInfo,
    isolate: *mut Isolate,
    mode: ReportStatisticsMode,
) -> bool {
    if (*ParseInfo::flags(info)).is_toplevel() {
        let mut maybe_outer_scope_info = MaybeDirectHandle_ScopeInfo::new();
        if SharedFunctionInfo::HasOuterScopeInfo(shared_info.op_arrow().op_arrow().op_arrow()) {
            maybe_outer_scope_info =
                MaybeDirectHandle_ScopeInfo::new_ScopeInfo_DirectHandle_ScopeInfo(direct_handle_ScopeInfo(
                    SharedFunctionInfo::GetOuterScopeInfo(shared_info.op_arrow().op_arrow().op_arrow()),
                    isolate,
                ));
        }
        return ParseProgram_MaybeDirectHandle_ScopeInfo(
            info,
            direct_handle_Script_Tagged_Script_Isolate_ptr_140(
                Cast_Script_HeapObject_Tagged(
                    SharedFunctionInfo::script(shared_info.op_arrow().op_arrow().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            ),
            maybe_outer_scope_info,
            isolate,
            mode,
        );
    }
    ParseFunction(info, shared_info, isolate, mode)
}
