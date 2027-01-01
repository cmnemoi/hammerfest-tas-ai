/* Drives the Flash Player of Adobe, loaded in it with LD_PRELOAD: it holds the keys, the clock and the seed of the dice.

   It only works with the Linux projector 32.0.0.465 in 64 bits, whose code is always at the same addresses.

   FLASH_ORDERS     a file with one line per frame: its milliseconds, the codes of the keys held, and the path of its
                    photograph if it has one
   FLASH_DICE       the file that receives the state of the dice after each frame
   FLASH_FIRST_ROLL the seed of the dice, in microseconds since 1970 */

#define _GNU_SOURCE
#include <dlfcn.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/mman.h>
#include <sys/syscall.h>
#include <sys/time.h>
#include <time.h>
#include <unistd.h>

#define START_OF_THE_PLAYER 0x400000UL
#define END_OF_THE_PLAYER 0x1600000UL
#define HEARTBEAT ((Callback)0x87ada0) /* What plays a frame of the game when it is due. */
#define CALL_THAT_SEEDS_THE_DICE 0x6edf15UL
#define PAGE 4096UL

#define MICROSECONDS_PER_SECOND 1000000ULL
#define MICROSECONDS_PER_MILLISECOND 1000ULL
#define MICROSECONDS_PER_FRAME 25000ULL
#define MICROSECONDS_PER_LOOK 20ULL

#define BEATS_BEFORE_THE_CLICK 600 /* They last 10 ms. The game downloads its files meanwhile. */
#define BEATS_FOR_THE_MOUSE_TO_ARRIVE 20
#define GAME_X 192 /* Where the player puts the game, in the middle of a screen of 1024x768 without a window manager. */
#define GAME_Y 178
#define GAME_WIDTH 420
#define GAME_HEIGHT 520
#define PLAY_X (GAME_X + 210)
#define PLAY_Y (GAME_Y + 260)
#define LEFT_BUTTON 1

#define MOST_KEYS 8
#define BITS_OF_ALL_KEYS 256
#define LONGEST_ORDER 4096

/* Declared here, so that the headers of GTK and X are not needed. */
typedef struct _XDisplay Display;
typedef int (*Callback)(void *);
extern Display *gdk_x11_get_default_xdisplay(void);
extern unsigned char XKeysymToKeycode(Display *, unsigned long);
extern int XFlush(Display *);
typedef struct _GdkDrawable GdkDrawable;
typedef struct _GdkPixbuf GdkPixbuf;
extern GdkDrawable *gdk_get_default_root_window(void);
extern void gdk_window_process_all_updates(void);
extern GdkPixbuf *gdk_pixbuf_get_from_drawable(GdkPixbuf *, GdkDrawable *, void *colors, int x, int y, int to_x, int to_y,
                                               int width, int height);
extern int gdk_pixbuf_save(GdkPixbuf *, const char *path, const char *type, void *error, ...);
extern void g_object_unref(void *);

struct order {
    uint64_t microseconds;
    unsigned long keys[MOST_KEYS];
    int key_count;
    char *photograph;
};

enum { NOT_YET = -1 };

static struct order *orders;
static long order_count;
static FILE *dice_file;
static uint64_t first_roll;

static volatile uint32_t *dice;
static volatile uint64_t now; /* In microseconds since the launch. */
static uint64_t launch;
static volatile int clock_is_driven;
static long beats;
static long first_beat = NOT_YET; /* The one of the first frame of the run. */

static uint64_t real_microseconds(void)
{
    struct timespec time;
    syscall(SYS_clock_gettime, CLOCK_MONOTONIC, &time);
    return time.tv_sec * MICROSECONDS_PER_SECOND + time.tv_nsec / 1000;
}

/* The clock of the game cuts off the microseconds, so a frame could last 24 or 26 ms: the clock has none. */
static uint64_t time_since_the_launch(void)
{
    if (!clock_is_driven)
        now = (real_microseconds() - launch) / MICROSECONDS_PER_MILLISECOND * MICROSECONDS_PER_MILLISECOND;
    return now;
}

static int is_the_player(const void *caller)
{
    uintptr_t address = (uintptr_t)caller;
    return orders && address > START_OF_THE_PLAYER && address < END_OF_THE_PLAYER;
}

int clock_gettime(clockid_t clock, struct timespec *time)
{
    if (!is_the_player(__builtin_return_address(0)))
        return syscall(SYS_clock_gettime, clock, time);
    /* The player takes 0 for a time that it does not know. */
    uint64_t origin = clock == CLOCK_REALTIME ? first_roll : MICROSECONDS_PER_SECOND;
    uint64_t microseconds = origin + time_since_the_launch();
    time->tv_sec = microseconds / MICROSECONDS_PER_SECOND;
    time->tv_nsec = microseconds % MICROSECONDS_PER_SECOND * 1000;
    return 0;
}

/* The player waits for this clock to advance within a frame. The game does not read it. */
int gettimeofday(struct timeval *restrict time, void *restrict zone)
{
    static long beat_of_the_last_look;
    static uint64_t spent_looking;

    if (!is_the_player(__builtin_return_address(0)))
        return syscall(SYS_gettimeofday, time, zone);
    uint64_t microseconds = first_roll + time_since_the_launch();
    if (clock_is_driven) {
        if (beat_of_the_last_look != beats)
            spent_looking = 0;
        beat_of_the_last_look = beats;
        if (spent_looking + MICROSECONDS_PER_LOOK < MICROSECONDS_PER_FRAME)
            spent_looking += MICROSECONDS_PER_LOOK;
        microseconds += spent_looking;
    }
    time->tv_sec = microseconds / MICROSECONDS_PER_SECOND;
    time->tv_usec = microseconds % MICROSECONDS_PER_SECOND;
    return 0;
}

/* The player would take the milliseconds since its launch. It calls this with the address of the dice. */
static uint32_t seed_of_the_dice(volatile uint32_t *dice_to_seed)
{
    dice = dice_to_seed;
    return (uint32_t)first_roll;
}

/* The call only reaches code that is near, so it goes through a page put there. */
static void choose_the_seed(void)
{
    unsigned char *relay = mmap((void *)0x10000000, PAGE, PROT_READ | PROT_WRITE | PROT_EXEC,
                                MAP_PRIVATE | MAP_ANONYMOUS | MAP_FIXED_NOREPLACE, -1, 0);
    if (relay == MAP_FAILED) {
        perror("driver of Flash Player");
        _exit(1);
    }
    const unsigned char move_to_rax[] = {0x48, 0xb8}, jump_to_rax[] = {0xff, 0xe0};
    uint64_t destination = (uint64_t)seed_of_the_dice;
    memcpy(relay, move_to_rax, sizeof move_to_rax);
    memcpy(relay + sizeof move_to_rax, &destination, sizeof destination);
    memcpy(relay + sizeof move_to_rax + sizeof destination, jump_to_rax, sizeof jump_to_rax);

    void *page = (void *)(CALL_THAT_SEEDS_THE_DICE & ~(PAGE - 1));
    const unsigned long length_of_a_call = 5;
    int32_t distance = (int32_t)((long)relay - (long)(CALL_THAT_SEEDS_THE_DICE + length_of_a_call));
    mprotect(page, 2 * PAGE, PROT_READ | PROT_WRITE | PROT_EXEC);
    memcpy((void *)(CALL_THAT_SEEDS_THE_DICE + 1), &distance, sizeof distance);
    mprotect(page, 2 * PAGE, PROT_READ | PROT_EXEC);
}

static void read_orders(const char *path)
{
    char line[LONGEST_ORDER];
    FILE *file = fopen(path, "r");
    long room = 0;
    while (file && fgets(line, sizeof line, file)) {
        if (order_count == room) {
            room = room ? 2 * room : 1024;
            orders = realloc(orders, room * sizeof *orders);
        }
        struct order *order = &orders[order_count++];
        char *rest;
        order->microseconds = strtoull(line, &rest, 10) * MICROSECONDS_PER_MILLISECOND;
        order->key_count = 0;
        order->photograph = NULL;
        for (char *word = strtok(rest, " \n"); word; word = strtok(NULL, " \n")) {
            if (*word == '/')
                order->photograph = strdup(word);
            else if (order->key_count < MOST_KEYS)
                order->keys[order->key_count++] = strtoul(word, NULL, 16);
        }
    }
    if (file)
        fclose(file);
}

__attribute__((constructor)) static void take_control(void)
{
    unsetenv("LD_PRELOAD"); /* The programs that the player launches are not the player. */
    launch = real_microseconds();
    first_roll = strtoull(getenv("FLASH_FIRST_ROLL"), NULL, 10);
    dice_file = fopen(getenv("FLASH_DICE"), "w");
    choose_the_seed();
    read_orders(getenv("FLASH_ORDERS"));
}

static int run_has_begun(void)
{
    return first_beat != NOT_YET;
}

/* The game reads the keyboard here at each frame, from the very first one. */
int XQueryKeymap(Display *display, char keymap[BITS_OF_ALL_KEYS / 8])
{
    if (!clock_is_driven || !is_the_player(__builtin_return_address(0))) {
        int (*query)(Display *, char *) = dlsym(RTLD_NEXT, "XQueryKeymap");
        return query(display, keymap);
    }
    if (!run_has_begun())
        first_beat = beats;
    const struct order *order = &orders[beats - first_beat];
    memset(keymap, 0, BITS_OF_ALL_KEYS / 8);
    for (int held = 0; held < order->key_count; held++) {
        unsigned char key = XKeysymToKeycode(display, order->keys[held]);
        keymap[key / 8] |= 1 << key % 8;
    }
    return 1;
}

static void click_on_play(void)
{
    static int (*move)(Display *, int, int, int, unsigned long);
    static int (*press)(Display *, unsigned, int, unsigned long);
    Display *display = gdk_x11_get_default_xdisplay();

    if (!move) {
        void *library = dlopen("libXtst.so.6", RTLD_NOW);
        if (!library) {
            fprintf(stderr, "driver of Flash Player: %s\n", dlerror());
            _exit(1);
        }
        move = dlsym(library, "XTestFakeMotionEvent");
        press = dlsym(library, "XTestFakeButtonEvent");
    }
    if (beats == BEATS_BEFORE_THE_CLICK - BEATS_FOR_THE_MOUSE_TO_ARRIVE)
        move(display, 0, PLAY_X, PLAY_Y, 0);
    if (beats == BEATS_BEFORE_THE_CLICK)
        press(display, LEFT_BUTTON, 1, 0);
    if (beats == BEATS_BEFORE_THE_CLICK + 1)
        press(display, LEFT_BUTTON, 0, 0);
    XFlush(display);
}

static void end_after_the_last_order(void)
{
    if (run_has_begun() && beats - first_beat == order_count) {
        fclose(dice_file);
        _exit(0);
    }
}

static void take_photograph(const char *path)
{
    gdk_window_process_all_updates(); /* The player only asks GTK to draw the frame later. */
    GdkPixbuf *photograph = gdk_pixbuf_get_from_drawable(NULL, gdk_get_default_root_window(), NULL, GAME_X, GAME_Y, 0, 0,
                                                         GAME_WIDTH, GAME_HEIGHT);
    if (!photograph || !gdk_pixbuf_save(photograph, path, "png", NULL, NULL)) {
        fprintf(stderr, "driver of Flash Player: no photograph in %s\n", path);
        _exit(1);
    }
    g_object_unref(photograph);
}

static int beat(void *game)
{
    end_after_the_last_order();
    if (!run_has_begun())
        click_on_play();
    if (beats == BEATS_BEFORE_THE_CLICK) {
        time_since_the_launch();
        clock_is_driven = 1;
    }
    if (clock_is_driven)
        now += run_has_begun() ? orders[beats - first_beat].microseconds : MICROSECONDS_PER_FRAME;
    int continues = HEARTBEAT(game);
    if (run_has_begun()) {
        fprintf(dice_file, "%u\n", *dice);
        const char *photograph = orders[beats - first_beat].photograph;
        if (photograph)
            take_photograph(photograph);
    }
    beats++;
    return continues;
}

static unsigned (*add_timeout)(unsigned, Callback, void *);

/* Once the run has begun, nothing depends on the real time: the beats follow each other without a pause. */
static int beat_until_the_run_begins(void *game)
{
    int continues = beat(game);
    if (!run_has_begun())
        return continues;
    add_timeout(0, beat, game);
    return 0;
}

unsigned g_timeout_add(unsigned milliseconds, Callback callback, void *argument)
{
    if (!add_timeout)
        add_timeout = dlsym(RTLD_NEXT, "g_timeout_add");
    return add_timeout(milliseconds, callback == HEARTBEAT ? beat_until_the_run_begins : callback, argument);
}
