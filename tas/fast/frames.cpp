// Prints a saved solution as one JSON line per frame, for video/compare_with_record.py.
// Usage: frames LEVEL SOLUTION.bin
#include "game.hpp"

#ifndef LONGEST_LEVEL
#define LONGEST_LEVEL 330
#endif

struct Solution {
    signed char direction[LONGEST_LEVEL];
    bool jump[LONGEST_LEVEL], bomb[LONGEST_LEVEL], down[LONGEST_LEVEL];
    int entry_x;
    uint32_t seed;
};

const int WARP_LEVEL = 10;
const char* STATES[] = {"healthy", "frozen", "knocked", "dying"};

static const char* kind_of(const E& entity) {
    switch (entity.k) {
        case 'I': return "igor";
        case 'b': return "bomb";
        case 's': return "seed";
        case 'C': return "cherry";
        case 'O': return "orange";
        case 'P': return "apple";
        default: return "banana";
    }
}

static const char* state_of(const E& entity) {
    return STATES[entity.kill ? 3 : entity.fr ? 1 : entity.kk ? 2 : 0];
}

static void print_frame(const Sim& game) {
    printf("[");
    const char* separator = "";
    for (int index = 0; index < game.n; index++) {
        const E& entity = game.e[index];
        if (!entity.alive) continue;
        printf("%s{\"kind\":\"%s\",\"x\":%.1f,\"y\":%.1f,\"state\":\"%s\",\"facing\":%d,\"weapon\":%d}", separator,
               kind_of(entity), entity.x, entity.y, state_of(entity), entity.dir, entity.w);
        separator = ",";
    }
    puts("]");
}

int main(int argument_count, char** arguments) {
    if (argument_count != 3) return 2;
    int level_number = atoi(arguments[1]);
    if (level_number == WARP_LEVEL) return fputs("level 10 is filmed in the real game\n", stderr), 2;
    Solution solution;
    FILE* file = fopen(arguments[2], "rb");
    if (!file || !fread(&solution, sizeof solution, 1, file)) return 1;
    consts();
    Level level;
    load(level, level_number);
    Sim game;
    game.init(&level, solution.entry_x, -201, solution.seed, false);
    for (int frame = 0; frame < LONGEST_LEVEL && !game.out && !game.dead; frame++) {
        game.step({solution.direction[frame], solution.jump[frame], solution.bomb[frame], solution.down[frame]});
        print_frame(game);
    }
    return game.out ? 0 : 1;
}
