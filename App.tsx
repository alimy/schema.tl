import { mount, Text, View } from "nsh";
import { Window } from "nsh/desktop";
import { SchemaApi } from "tl-schema-explorer-native";

function App() {
  return (
    <Window id="main" title="TL-Schema Explorer">
      <View style={{ flex: 1 }}>
        <Text>{"Layer " + SchemaApi.layer()}</Text>
      </View>
    </Window>
  );
}

mount(() => <App />);
