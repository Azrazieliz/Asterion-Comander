"""Structured concurrency support for explicitly awaited original source calls."""
import asyncio

async def gather(*awaitables):
    tasks = [asyncio.ensure_future(value) for value in awaitables]
    try:
        # Preserve declared operand order irrespective of completion order.
        return await asyncio.gather(*tasks)
    except BaseException:
        for task in tasks:
            if not task.done():
                task.cancel()
        await asyncio.gather(*tasks, return_exceptions=True)
        raise
