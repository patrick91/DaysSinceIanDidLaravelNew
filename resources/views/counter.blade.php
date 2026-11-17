<!DOCTYPE html>
<html lang="{{ str_replace('_', '-', app()->getLocale()) }}" class="bg-white antialiased dark:bg-zinc-950">
    <head>
        <meta charset="utf-8">
        <meta name="viewport" content="width=device-width, initial-scale=1">

        <title>Days since Ian did Laravel New</title>
        <meta name="description" content="It has been {{ $days }} {{ Str::plural('day', $days) }} since Ian Landsman did laravel new.">

        <link rel="preconnect" href="https://rsms.me/">
        <link rel="stylesheet" href="https://rsms.me/inter/inter.css">
        <link rel="preconnect" href="https://fonts.googleapis.com">
        <link rel="preconnect" href="https://fonts.gstatic.com" crossorigin>
        <link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Geist+Mono:wght@400..700&display=swap">

        @vite(['resources/css/app.css', 'resources/js/app.js'])
    </head>
    <body class="font-sans text-zinc-950 dark:text-white">
        <div class="isolate flex min-h-dvh flex-col">
            <main class="flex flex-1 flex-col justify-center py-16 sm:py-24">
                <div class="mx-auto flex w-full max-w-2xl flex-col gap-16 px-4 sm:px-6">
                    <section
                        aria-labelledby="counter-title"
                        data-since="{{ $tweetedAt->toIso8601String() }}"
                        class="overflow-hidden rounded-2xl border border-zinc-950/10 dark:border-white/10 dark:bg-zinc-900"
                    >
                        <div class="hazard-stripes h-3" aria-hidden="true"></div>

                        <div class="flex flex-col items-center gap-2 px-6 py-10 text-center sm:p-12">
                            <p class="font-mono text-sm/6 font-medium tracking-wide text-zinc-500 uppercase dark:text-zinc-400">Safety notice</p>
                            <p class="text-xl/8 text-zinc-600 dark:text-zinc-400">It has been</p>
                            <p data-days class="text-9xl font-semibold tracking-tighter text-laravel tabular-nums sm:text-counter">{{ $days }}</p>
                            <h1 id="counter-title" class="text-3xl font-semibold tracking-tight text-balance sm:text-4xl">
                                <span data-unit>{{ Str::plural('day', $days) }}</span> since Ian did <code class="code-inline font-bold">laravel new</code>
                            </h1>
                        </div>

                        <dl class="grid divide-y divide-zinc-950/10 border-t border-zinc-950/10 text-center sm:grid-cols-2 sm:divide-x sm:divide-y-0 dark:divide-white/10 dark:border-white/10">
                            <div class="flex flex-col gap-1 p-6">
                                <dt class="text-base/7 font-medium sm:text-sm/6">Last incident</dt>
                                <dd class="text-base/7 text-zinc-600 sm:text-sm/6 dark:text-zinc-400">
                                    <a href="{{ $tweetUrl }}" class="text-zinc-950 underline decoration-zinc-950/20 underline-offset-4 hover:decoration-zinc-950 dark:text-white dark:decoration-white/30 dark:hover:decoration-white">
                                        <time datetime="{{ $tweetedAt->toIso8601String() }}">{{ $tweetedAt->format('M j, Y · g:i A T') }}</time>
                                    </a>
                                </dd>
                            </div>
                            <div class="flex flex-col gap-1 p-6">
                                <dt class="text-base/7 font-medium sm:text-sm/6">Time on the clock</dt>
                                <dd data-clock class="font-mono text-base/7 text-zinc-600 tabular-nums sm:text-sm/6 dark:text-zinc-400">{{ $clock }}</dd>
                            </div>
                        </dl>
                    </section>

                    <figure class="flex flex-col items-center gap-4 text-center">
                        <blockquote cite="{{ $tweetUrl }}" class="text-2xl/9 font-medium tracking-tight">
                            <p class="relative before:absolute before:inline before:-translate-x-full before:content-['\201C'] after:inline after:content-['\201D']">Get ready to reset the clock @patrick91 😬</p>
                        </blockquote>
                        <figcaption class="text-base/7 text-zinc-600 sm:text-sm/6 dark:text-zinc-400">
                            <a href="https://x.com/IanLandsman" class="font-semibold text-zinc-950 hover:underline dark:text-white">Ian Landsman</a>
                            <span>@IanLandsman</span>
                            <span aria-hidden="true">·</span>
                            <a href="{{ $tweetUrl }}" class="hover:underline"><time datetime="{{ $tweetedAt->toIso8601String() }}">{{ $tweetedAt->format('M j, Y') }}</time></a>
                        </figcaption>
                        <p class="text-base/7 text-zinc-600 sm:text-sm/6 dark:text-zinc-400">
                            Confessed on <a href="{{ $episodeUrl }}" class="font-semibold text-zinc-950 hover:underline dark:text-white">Mostly Technical 158: Oops!...Ian Did It Again</a>
                        </p>
                    </figure>
                </div>
            </main>

            <footer class="py-8">
                <p class="mx-auto max-w-2xl px-4 text-center text-base/7 text-zinc-500 sm:px-6 sm:text-sm/6 dark:text-zinc-400">Built with <code class="code-inline font-[450]">laravel new</code>, naturally.</p>
            </footer>
        </div>
    </body>
</html>
