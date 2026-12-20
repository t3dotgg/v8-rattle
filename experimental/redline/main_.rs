// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/main.cc

use crate::experimental::redline::base::flags::Flags;
use crate::experimental::redline::base::log::{LogLevel, log, set_log_level};
use crate::experimental::redline::commands::amplify_command::AMPLIFY_COMMAND;
use crate::experimental::redline::commands::command::{Command, EXIT_OK, EXIT_USAGE};
use crate::experimental::redline::commands::exec_command::EXEC_COMMAND;
use crate::experimental::redline::commands::fuzz_command::FUZZ_COMMAND;
use crate::experimental::redline::commands::minimize_command::MINIMIZE_COMMAND;
use crate::experimental::redline::commands::mutate_command::{AUDIT_COMMAND, MUTATE_COMMAND};
use crate::experimental::redline::commands::parse_command::PARSE_COMMAND;
use crate::experimental::redline::commands::replay_command::REPLAY_COMMAND;
use crate::experimental::redline::commands::roundtrip_command::ROUNDTRIP_COMMAND;
use crate::experimental::redline::commands::selftest_command::SELFTEST_COMMAND;
use crate::experimental::redline::commands::shell_command::SHELL_COMMAND;
use crate::imports::{stderr, strcmp};
use crate::lib::memory::allocator;
use crate::lib::string::{CharTraitsI8, basic_string, eq_str};
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::VectorStringAllocator;

// redline: a coverage-guided JavaScript fuzzer for d8.
//
//   redline <command> [--flags] [args]
//
// Run "redline help" for the list of commands and "redline help <command>"
// for the flags of one command.

pub static LOG: rt::Const<*const i8> = rt::Const::new(c"redline".as_ptr());

pub static GLOBAL_FLAGS_HELP: rt::Const<[i8; 625]> = rt::Const::new(rt::chars(b"global flags:\n  --log-level=verbose|info|warning|error   (default info)\n  --verbose                                 same as --log-level=verbose\n\ntarget flags (commands that run d8):\n  --d8=PATH                   the instrumented d8 (or $REDLINE_D8)\n  --d8-args=\"--a --b\"         replace the default d8 flags\n  --d8-extra-args=\"--c\"       append to the d8 flags\n  --d8-env=K=V,K2=V2          extra environment variables for d8\n  --timeout-ms=N              per-execution timeout (default 1000)\n  --max-execs-before-respawn=N  respawn d8 after N executions (1000)\n  --no-capture-output         do not capture d8 stdout/stderr\n"));

pub static VERSION_COMMAND: rt::Const<Command> = rt::Const::new(Command {
    name: c"version".as_ptr(),
    summary: c"Print the V8 version this binary was built from".as_ptr(),
    usage: c"usage: redline version\n".as_ptr(),
    run: Some(run_version),
});

pub static HELP_COMMAND: rt::Const<Command> = rt::Const::new(Command {
    name: c"help".as_ptr(),
    summary: c"Show help for a command".as_ptr(),
    usage: c"usage: redline help [command]\n".as_ptr(),
    run: Some(run_help),
});

pub static COMMANDS: rt::Const<[*const Command; 13]> = rt::Const::new([
    FUZZ_COMMAND.p(),
    SHELL_COMMAND.p(),
    MUTATE_COMMAND.p(),
    AUDIT_COMMAND.p(),
    MINIMIZE_COMMAND.p(),
    AMPLIFY_COMMAND.p(),
    EXEC_COMMAND.p(),
    REPLAY_COMMAND.p(),
    PARSE_COMMAND.p(),
    ROUNDTRIP_COMMAND.p(),
    SELFTEST_COMMAND.p(),
    VERSION_COMMAND.p(),
    HELP_COMMAND.p(),
]);

pub unsafe fn find_command(name: *const basic_string<i8>) -> *const Command {
    for command in rt::values_in(COMMANDS.p()) {
        if eq_str(name, (*command).name) {
            return command;
        }
    }
    std::ptr::null::<Command>()
}

pub unsafe fn print_command_list() {
    rt::printf(c"usage: redline <command> [flags] [args]\n\ncommands:\n".as_ptr(), rt::va!());
    for command in rt::values_in(COMMANDS.p()) {
        rt::printf(c"  %-10s %s\n".as_ptr(), rt::va!((*command).name, (*command).summary));
    }
    rt::printf(c"\n%s".as_ptr(), rt::va!(GLOBAL_FLAGS_HELP.p() as *const i8));
}

pub unsafe fn run_version(p1: *const Flags) -> i32 {
    rt::printf(c"redline (V8 %s)\n".as_ptr(), rt::va!(c"15.9.128.73".as_ptr()));
    EXIT_OK
}

pub unsafe fn run_help(flags: *const Flags) -> i32 {
    if VectorStringAllocator::empty(Flags::positional(flags)) {
        print_command_list();
        return EXIT_OK;
    }
    let command = find_command(VectorStringAllocator::index_const(Flags::positional(flags), 0));
    if command.is_null() {
        rt::fprintf(
            *stderr.p(),
            c"Unknown command '%s'\n".as_ptr(),
            rt::va!(<basic_string<i8>>::c_str(VectorStringAllocator::index_const(Flags::positional(flags), 0))),
        );
        print_command_list();
        return EXIT_USAGE;
    }
    rt::printf(c"%s\n%s".as_ptr(), rt::va!((*command).usage, GLOBAL_FLAGS_HELP.p() as *const i8));
    EXIT_OK
}

pub unsafe fn apply_global_flags(flags: *const Flags) -> bool {
    rt::local!(level_, basic_string<i8>);
    {
        rt::temp!(t, basic_string<i8>);
        Flags::get_string(
            level_,
            flags,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"log-level".as_ptr(),
                __size: 9,
                _of: std::marker::PhantomData,
            },
            {
                <basic_string<i8>>::construct_with_s(t.p(), c"info".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            },
        );
    }
    let _level = rt::guard(level_);
    if Flags::get_bool(
        flags,
        basic_string_view::<i8, CharTraitsI8> { __data: c"verbose".as_ptr(), __size: 7, _of: std::marker::PhantomData },
        false,
    ) {
        <basic_string<i8>>::assign_str_2(level_, c"verbose".as_ptr());
    }
    if eq_str(level_, c"verbose".as_ptr()) {
        set_log_level(LogLevel::Verbose);
    } else if eq_str(level_, c"info".as_ptr()) {
        set_log_level(LogLevel::Info);
    } else if eq_str(level_, c"warning".as_ptr()) {
        set_log_level(LogLevel::Warning);
    } else if eq_str(level_, c"error".as_ptr()) {
        set_log_level(LogLevel::Error);
    } else {
        rt::fprintf(*stderr.p(), c"Unknown --log-level=%s\n".as_ptr(), rt::va!(<basic_string<i8>>::c_str(level_)));
        return false;
    }
    true
}

pub unsafe fn main_(argc: i32, argv: *const *const i8) -> i32 {
    if argc < 2 || strcmp(*argv.add(1), c"--help".as_ptr()) == 0 || strcmp(*argv.add(1), c"-h".as_ptr()) == 0 {
        print_command_list();
        return if argc < 2 { EXIT_USAGE } else { EXIT_OK };
    }
    let command: *const Command = {
        rt::temp!(t, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(t.p(), *argv.add(1), rt::zeroed!(allocator<i8>));
        find_command(t.live())
    };
    if command.is_null() {
        rt::fprintf(*stderr.p(), c"Unknown command '%s'\n\n".as_ptr(), rt::va!(*argv.add(1)));
        print_command_list();
        return EXIT_USAGE;
    }
    rt::object!(flags = Flags::parse(argc, argv, 2));
    if Flags::get_bool(
        flags,
        basic_string_view::<i8, CharTraitsI8> { __data: c"help".as_ptr(), __size: 4, _of: std::marker::PhantomData },
        false,
    ) {
        rt::printf(c"%s\n%s".as_ptr(), rt::va!((*command).usage, GLOBAL_FLAGS_HELP.p() as *const i8));
        return EXIT_OK;
    }
    if !apply_global_flags(flags) {
        return EXIT_USAGE;
    }
    let result: i32 = rt::known((*command).run)(flags);
    // A command that stopped early on an error has not read its remaining
    // flags; reporting those as typos would only bury the real error.
    if result == EXIT_OK {
        {
            rt::object!(VectorStringAllocator, range = Flags::unused_flags(flags));
            for unused in rt::each(VectorStringAllocator::begin(range).__i, VectorStringAllocator::end(range).__i) {
                log(
                    LogLevel::Warning,
                    *LOG.p(),
                    c"Flag --%s is not used by '%s' (typo?)".as_ptr(),
                    rt::va!(<basic_string<i8>>::c_str(unused), (*command).name),
                );
            }
        }
    }
    result
}

pub unsafe fn main_i8(argc: i32, argv: *mut *mut i8) -> i32 { main_(argc, argv as *const *const i8) }
