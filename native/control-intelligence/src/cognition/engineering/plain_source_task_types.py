import math

def validate(shape, value):
    kind=shape['kind']
    valid=False
    if kind=='null': valid=value is None
    elif kind=='string': valid=type(value) is str
    elif kind=='boolean': valid=type(value) is bool
    elif kind in ('integer','unsignedInteger'):
        valid=type(value) is int and shape.get('minimum',0 if kind=='unsignedInteger' else -(2**63)) <= value <= shape.get('maximum',2**64-1 if kind=='unsignedInteger' else 2**63-1)
    elif kind=='number': valid=type(value) in (int,float) and math.isfinite(value)
    elif kind=='array':
        valid=type(value) is list and ('length' not in shape or len(value)==shape['length'])
        if valid:
            for item in value: validate(shape['items'],item)
    elif kind=='record':
        fields=shape['fields']
        valid=type(value) is dict and (shape.get('additional',True) or not set(value)-set(fields))
        if valid:
            for key, sub in fields.items():
                if key in value: validate(sub,value[key])
                elif key not in shape.get('optionalFields',[]): valid=False
    elif kind=='union':
        for alternative in shape['options']:
            try: validate(alternative,value)
            except ValueError: continue
            else: valid=True; break
    if not valid:
        raise ValueError('value does not match original source type: '+kind)
