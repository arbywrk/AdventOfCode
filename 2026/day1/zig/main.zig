const std = @import("std");

pub fn main(init: std.process.Init) !void {
    var alloc = init.arena.allocator();

    const numbers = try std.Io.Dir.cwd().readFileAlloc(init.io, "../input.txt", alloc, .unlimited);
    defer alloc.free(numbers);

    var map: std.AutoHashMap(u64, u64) = .init(alloc);
    defer map.deinit();

    var file_it = std.mem.tokenizeAny(u8, numbers, "\r\n");
    while (file_it.next()) |line| {
        const number = try std.fmt.parseInt(u64, line, 10);
        const result = try map.getOrPut(number);
        if (result.found_existing) {
            result.value_ptr.* += 1;
        } else {
            result.value_ptr.* = 1;
        }
    }

    const Entry = struct { number: u64, count: u64 };
    var best: [3]Entry = undefined;
    var len: usize = 0;

    var map_it = map.iterator();
    while (map_it.next()) |entry| {
        const candidat: Entry = .{ .number = entry.key_ptr.*, .count = entry.value_ptr.* };

        var pos = len;
        while (pos > 0 and best[pos - 1].count < candidat.count) : (pos -= 1) {}

        if (pos < 3) {
            var idx: usize = @min(len, 2);
            while (idx > pos) : (idx -= 1) {
                best[idx] = best[idx - 1];
            }
            best[idx] = candidat;
            if (len < 3) {
                len += 1;
            }
        }
    }

    var result: u64 = 1;
    for (best[0..len]) |entry| {
        result *= entry.number;
    }

    var stdout_file_writer: std.Io.File.Writer = .init(.stdout(), init.io, &.{});
    var stdout_writer = &stdout_file_writer.interface;
    try stdout_writer.print("{d}\n", .{result});

    return;
}
