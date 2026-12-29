import javax.swing.*;
import java.awt.*;
import java.util.*;
import java.util.List;

/** Editors for the exact original generated type graph. A record is not a
 * generic text field: nested fields, optionality, scalar choices and array
 * rows have independent editable controls. */
final class StateContractDesktopEditors {
    static final Object MISSING=new Object();
    interface Editor{JComponent view();Object value();}
    private static JPanel column(){JPanel p=new JPanel();p.setLayout(new BoxLayout(p,BoxLayout.Y_AXIS));return p;}
    static Editor make(String name,Object declared,Object initial){
        Map<String,Object> shape=StateContractValues.record(declared);String kind=String.valueOf(shape.get("kind"));
        JPanel box=column();box.setBorder(BorderFactory.createTitledBorder(name));box.setAlignmentX(Component.LEFT_ALIGNMENT);
        if("record".equals(kind)){
            Map<String,Object> fields=StateContractValues.record(shape.get("fields"));Map<String,Object> old=initial instanceof Map<?,?>?StateContractValues.record(initial):Map.of();
            Map<String,Editor> editors=new LinkedHashMap<>();Map<String,JCheckBox> enabled=new LinkedHashMap<>();
            for(var f:fields.entrySet()){
                Map<String,Object> fs=StateContractValues.record(f.getValue());Editor e=make(f.getKey(),fs,old.getOrDefault(f.getKey(),MISSING));editors.put(f.getKey(),e);
                boolean optional=Boolean.TRUE.equals(fs.get("optional"))||shape.get("optionalFields") instanceof List<?> list&&list.contains(f.getKey());
                if(optional){JCheckBox use=new JCheckBox("Include "+f.getKey(),old.containsKey(f.getKey()));enabled.put(f.getKey(),use);box.add(use);}
                box.add(e.view());
            }
            return checked(box,shape,()->{Map<String,Object> out=new LinkedHashMap<>();editors.forEach((k,e)->{if(!enabled.containsKey(k)||enabled.get(k).isSelected())out.put(k,e.value());});return out;});
        }
        if("array".equals(kind)){
            List<Editor> rows=new ArrayList<>();JPanel items=column();box.add(items);JButton add=new JButton("Add item");box.add(add);
            java.util.function.Consumer<Object> append=value->{Editor row=make("Item",shape.get("items"),value);rows.add(row);JPanel line=new JPanel(new BorderLayout());line.add(row.view(),BorderLayout.CENTER);JButton remove=new JButton("Remove");line.add(remove,BorderLayout.EAST);remove.addActionListener(e->{rows.remove(row);items.remove(line);items.revalidate();items.repaint();});items.add(line);items.revalidate();items.repaint();};
            if(initial instanceof List<?> list)list.forEach(append);add.addActionListener(e->append.accept(MISSING));
            return checked(box,shape,()->rows.stream().map(Editor::value).toList());
        }
        if("boolean".equals(kind)){
            JComboBox<String> values=new JComboBox<>(new String[]{"Select","True","False"});if(initial instanceof Boolean b)values.setSelectedIndex(b?1:2);box.add(values);
            return checked(box,shape,()->{if(values.getSelectedIndex()==0)throw new IllegalArgumentException("Select "+name);return values.getSelectedIndex()==1;});
        }
        if("null".equals(kind)){box.add(new JLabel("Null"));return checked(box,shape,()->null);}
        JTextField field=new JTextField(initial==MISSING?"":("string".equals(kind)&&initial instanceof String s?s:StateContractValues.encode(initial)),28);field.getAccessibleContext().setAccessibleName(name);field.setMaximumSize(new Dimension(Integer.MAX_VALUE,32));box.add(field);
        return checked(box,shape,()->"string".equals(kind)?field.getText():StateContractValues.parse(field.getText()));
    }
    private static Editor checked(JComponent view,Object shape,java.util.function.Supplier<Object> raw){
        return new Editor(){public JComponent view(){return view;}public Object value(){Object value=raw.get();if(!StateContractValues.matches(shape,value))throw new IllegalArgumentException("Original field type or constraint mismatch");return value;}};
    }
}
