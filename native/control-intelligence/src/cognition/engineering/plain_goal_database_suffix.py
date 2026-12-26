
@contextmanager
def connection(path: str):
    tx = sqlite3.connect(path, timeout=10)
    tx.row_factory = sqlite3.Row
    try:
        tx.execute("PRAGMA foreign_keys=ON")
        tx.executescript(SCHEMA)
        yield tx
    finally:
        tx.close()

@contextmanager
def transaction(path: str):
    with connection(path) as tx:
        tx.execute("BEGIN IMMEDIATE")
        try:
            yield tx
            tx.commit()
        except BaseException:
            tx.rollback()
            raise
