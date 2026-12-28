"""Exact original revision/receipt transaction on explicitly selected JSON state."""
import json
import os
import tempfile
from contextlib import contextmanager

@contextmanager
def locked(path):
    # Use a process-owned OS lock, not a stale lock sentinel. Crash/restart
    # releases the ownership without removing another process's lock inode.
    with open(path + ".asterion.lock", "a+b") as lock:
        if os.name == "nt":
            import msvcrt
            if os.fstat(lock.fileno()).st_size == 0:
                lock.write(b"\0")
                lock.flush()
            lock.seek(0)
            msvcrt.locking(lock.fileno(), msvcrt.LK_LOCK, 1)
            try:
                yield
            finally:
                lock.seek(0)
                msvcrt.locking(lock.fileno(), msvcrt.LK_UNLCK, 1)
        else:
            import fcntl
            fcntl.flock(lock.fileno(), fcntl.LOCK_EX)
            try:
                yield
            finally:
                fcntl.flock(lock.fileno(), fcntl.LOCK_UN)

def step(path, data, run, state_field):
    if state_field != "state":
        raise ValueError("exact original state field required")
    with locked(path):
        temp = None
        try:
            request = dict(data)
            try:
                with open(path, "r", encoding="utf-8") as observed:
                    request["state"] = json.load(observed)
            except FileNotFoundError:
                if "state" not in request:
                    raise ValueError("explicit original initial state required")
            prior = request["state"]
            result = run(request)
            successor = result["state"]
            if result["status"] != "committed":
                if successor != prior:
                    raise ValueError("uncommitted source transition attempted to mutate state")
                return result
            if successor["revision"] != prior["revision"] + 1:
                raise ValueError("original committed revision mismatch")
            parent = os.path.dirname(os.path.abspath(path))
            with tempfile.NamedTemporaryFile(mode="w", encoding="utf-8", dir=parent, delete=False) as stream:
                temp = stream.name
                json.dump(successor, stream, ensure_ascii=False, allow_nan=False)
                stream.flush()
                os.fsync(stream.fileno())
            os.replace(temp, path)
            temp = None
            if hasattr(os, "O_DIRECTORY"):
                directory = os.open(parent, os.O_RDONLY | os.O_DIRECTORY)
                try:
                    os.fsync(directory)
                finally:
                    os.close(directory)
            return result
        finally:
            if temp is not None:
                try:
                    os.unlink(temp)
                except FileNotFoundError:
                    pass
