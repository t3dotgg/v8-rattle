// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/main.cc

use crate::experimental::redline::base::flags::Flags;
use crate::experimental::redline::base::log::{Log, SetLogLevel, log_level};
use crate::experimental::redline::commands::amplify_command::kAmplifyCommand;
use crate::experimental::redline::commands::command::{Command, kExitOk, kExitUsage};
use crate::experimental::redline::commands::exec_command::kExecCommand;
use crate::experimental::redline::commands::fuzz_command::kFuzzCommand;
use crate::experimental::redline::commands::minimize_command::kMinimizeCommand;
use crate::experimental::redline::commands::mutate_command::{kAuditCommand, kMutateCommand};
use crate::experimental::redline::commands::parse_command::kParseCommand;
use crate::experimental::redline::commands::replay_command::kReplayCommand;
use crate::experimental::redline::commands::roundtrip_command::kRoundtripCommand;
use crate::experimental::redline::commands::selftest_command::kSelftestCommand;
use crate::experimental::redline::commands::shell_command::kShellCommand;
use crate::imports::{stderr, strcmp};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::vector_string;
use crate::lib::string::{basic_string, op_eq_i8_char_traits_i8_allocator_i8};
use crate::lib::string_view::basic_string_view;

// redline: a coverage-guided JavaScript fuzzer for d8.
//
//   redline <command> [--flags] [args]
//
// Run "redline help" for the list of commands and "redline help <command>"
// for the flags of one command.

pub static kLog: rt::Const<*const i8> = rt::Const::new(c"redline".as_ptr());

pub static kGlobalFlagsHelp: rt::Const<[i8; 625]> = rt::Const::new(rt::chars(b"global flags:\n  --log-level=verbose|info|warning|error   (default info)\n  --verbose                                 same as --log-level=verbose\n\ntarget flags (commands that run d8):\n  --d8=PATH                   the instrumented d8 (or $REDLINE_D8)\n  --d8-args=\"--a --b\"         replace the default d8 flags\n  --d8-extra-args=\"--c\"       append to the d8 flags\n  --d8-env=K=V,K2=V2          extra environment variables for d8\n  --timeout-ms=N              per-execution timeout (default 1000)\n  --max-execs-before-respawn=N  respawn d8 after N executions (1000)\n  --no-capture-output         do not capture d8 stdout/stderr\n"));

pub static kVersionCommand: rt::Const<Command> = rt::Const::new(Command {
    name: c"version".as_ptr(),
    summary: c"Print the V8 version this binary was built from".as_ptr(),
    usage: c"usage: redline version\n".as_ptr(),
    run: Some(RunVersion),
});

pub static kHelpCommand: rt::Const<Command> = rt::Const::new(Command {
    name: c"help".as_ptr(),
    summary: c"Show help for a command".as_ptr(),
    usage: c"usage: redline help [command]\n".as_ptr(),
    run: Some(RunHelp),
});

pub static kCommands: rt::Const<[*const Command; 13]> = rt::Const::new([
    kFuzzCommand.p(),
    kShellCommand.p(),
    kMutateCommand.p(),
    kAuditCommand.p(),
    kMinimizeCommand.p(),
    kAmplifyCommand.p(),
    kExecCommand.p(),
    kReplayCommand.p(),
    kParseCommand.p(),
    kRoundtripCommand.p(),
    kSelftestCommand.p(),
    kVersionCommand.p(),
    kHelpCommand.p(),
]);

pub unsafe fn FindCommand(name: *const basic_string<i8>) -> *const Command {
    for command in rt::values_in(kCommands.p()) {
        if op_eq_i8_char_traits_i8_allocator_i8(name, (*command).name) {
            return command;
        }
    }
    std::ptr::null::<Command>()
}

pub unsafe fn PrintCommandList() {
    rt::printf(c"usage: redline <command> [flags] [args]\n\ncommands:\n".as_ptr(), rt::va!());
    for command in rt::values_in(kCommands.p()) {
        rt::printf(c"  %-10s %s\n".as_ptr(), rt::va!((*command).name, (*command).summary));
    }
    rt::printf(c"\n%s".as_ptr(), rt::va!(kGlobalFlagsHelp.p() as *const i8));
}

pub unsafe fn RunVersion(p1: *const Flags) -> i32 {
    rt::printf(c"redline (V8 %s)\n".as_ptr(), rt::va!(c"15.9.128.73".as_ptr()));
    kExitOk
}

pub unsafe fn RunHelp(flags: *const Flags) -> i32 {
    if vector_string::empty(Flags::positional(flags)) {
        PrintCommandList();
        return kExitOk;
    }
    let command = FindCommand(vector_string::op_index_const(Flags::positional(flags), 0));
    if command.is_null() {
        rt::fprintf(
            *stderr.p(),
            c"Unknown command '%s'\n".as_ptr(),
            rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(vector_string::op_index_const(
                Flags::positional(flags),
                0
            ))),
        );
        PrintCommandList();
        return kExitUsage;
    }
    rt::printf(c"%s\n%s".as_ptr(), rt::va!((*command).usage, kGlobalFlagsHelp.p() as *const i8));
    kExitOk
}

pub unsafe fn ApplyGlobalFlags(flags: *const Flags) -> bool {
    rt::local!(level_, basic_string<i8>);
    {
        rt::temp!(t_1, basic_string<i8>);
        Flags::GetString(
            level_,
            flags,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"log-level".as_ptr(),
                __size_: 9,
                _of: std::marker::PhantomData,
            },
            {
                <basic_string<i8>>::ctor_0(t_1.p(), c"info".as_ptr(), rt::zeroed!(allocator<i8>));
                t_1.live()
            },
        );
    }
    let _level = rt::guard(level_);
    if Flags::GetBool(
        flags,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"verbose".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        },
        false,
    ) {
        <basic_string<i8>>::op_assign_i8_ptr(level_, c"verbose".as_ptr());
    }
    if op_eq_i8_char_traits_i8_allocator_i8(level_, c"verbose".as_ptr()) {
        SetLogLevel(log_level::kVerbose);
    } else if op_eq_i8_char_traits_i8_allocator_i8(level_, c"info".as_ptr()) {
        SetLogLevel(log_level::kInfo);
    } else if op_eq_i8_char_traits_i8_allocator_i8(level_, c"warning".as_ptr()) {
        SetLogLevel(log_level::kWarning);
    } else if op_eq_i8_char_traits_i8_allocator_i8(level_, c"error".as_ptr()) {
        SetLogLevel(log_level::kError);
    } else {
        rt::fprintf(
            *stderr.p(),
            c"Unknown --log-level=%s\n".as_ptr(),
            rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(level_)),
        );
        return false;
    }
    true
}

pub unsafe fn Main(argc: i32, argv: *const *const i8) -> i32 {
    if argc < 2 || strcmp(*argv.add(1), c"--help".as_ptr()) == 0 || strcmp(*argv.add(1), c"-h".as_ptr()) == 0 {
        PrintCommandList();
        return if argc < 2 { kExitUsage } else { kExitOk };
    }
    let command: *const Command = {
        rt::temp!(t_1, basic_string<i8>);
        <basic_string<i8>>::ctor_0(t_1.p(), *argv.add(1), rt::zeroed!(allocator<i8>));
        FindCommand(t_1.live())
    };
    if command.is_null() {
        rt::fprintf(*stderr.p(), c"Unknown command '%s'\n\n".as_ptr(), rt::va!(*argv.add(1)));
        PrintCommandList();
        return kExitUsage;
    }
    rt::local!(flags, Flags);
    Flags::Parse(flags, argc, argv, 2);
    let _flags = rt::guard(flags);
    if Flags::GetBool(
        flags,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"help".as_ptr(),
            __size_: 4,
            _of: std::marker::PhantomData,
        },
        false,
    ) {
        rt::printf(c"%s\n%s".as_ptr(), rt::va!((*command).usage, kGlobalFlagsHelp.p() as *const i8));
        return kExitOk;
    }
    if !ApplyGlobalFlags(flags) {
        return kExitUsage;
    }
    let result: i32 = rt::known((*command).run)(flags);
    // A command that stopped early on an error has not read its remaining
    // flags; reporting those as typos would only bury the real error.
    if result == kExitOk {
        {
            rt::local!(range_1, vector_string);
            Flags::UnusedFlags(range_1, flags);
            let _range_1 = rt::guard(range_1);
            for unused in rt::each(vector_string::begin(range_1).__i_, vector_string::end(range_1).__i_) {
                Log(
                    log_level::kWarning,
                    *kLog.p(),
                    c"Flag --%s is not used by '%s' (typo?)".as_ptr(),
                    rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(unused), (*command).name),
                );
            }
        }
    }
    result
}

pub unsafe fn main_(argc: i32, argv: *mut *mut i8) -> i32 { Main(argc, argv as *const *const i8) }
